"""Write csharp/src/Functions.g.cs and the function list of csharp/README.md.

Usage: gen_csharp.py [--check]
The input is the C header (capi/include/ricemath_datelogic.h), the error list (src/error.rs) and
the table docs/language-surface.md; the classification of the C arguments is the one of
tools/gen_python.py. The binding has no date logic: each C# method only converts its arguments,
calls the C function of the same name and converts the result.
--check fails when a written file is not equal to the generated text.
"""

import re
import sys

import gen_python as gp

ROOT = gp.ROOT
OUT = ROOT / "csharp" / "src" / "Functions.g.cs"
README = ROOT / "csharp" / "README.md"
CSTYPE = {
    "int64_t": "long",
    "int32_t": "int",
    "uint32_t": "uint",
    "size_t": "nuint",
    "double": "double",
}
PUBLIC = {
    "int64_t": "long",
    "int32_t": "int",
    "uint32_t": "uint",
    "size_t": "ulong",
    "double": "double",
}
KEYWORDS = {
    "from", "function", "out", "ref", "params", "string", "object", "event", "base", "in", "is", "as",
    "checked", "default", "fixed", "lock", "operator", "namespace", "new", "return", "this", "to", "value",
}  # fmt: skip
HANDLE_NATIVE = {
    "settings": "Settings",
    "recurrence": "Recurrence",
    "datevalue": "DateValue",
}
HANDLE_NATIVE["business_calendar"] = "BusinessCalendar"


def array_outputs():
    """{C function name without prefix: (length, C type)} for the outputs that the header calls an array."""
    text = gp.HEADER.read_text(encoding="utf-8")
    found = {}
    for m in re.finditer(
        r"an array of (\d+) `(\w+)`[^/]*\*/\s*int32_t rm_datelogic_(\w+)\(", text
    ):
        found[m.group(3)] = (int(m.group(1)), m.group(2))
    return found


ARRAYS = array_outputs()


def pascal(name):
    return "".join(w[:1].upper() + w[1:] for w in name.split("_"))


def camel(name):
    p = pascal(name)
    return p[:1].lower() + p[1:]


def ident(name):
    c = camel(name.removesuffix("_length"))
    return "@" + c if c in KEYWORDS else c


def nident(name):
    c = camel(name)
    return "@" + c if c in KEYWORDS else c


def native_type(p):
    """The C# type of a C parameter text (with its name)."""
    stars = p.count("*")
    words = p.replace("*", " ").replace("const ", " ").split()
    base = words[0]
    if base == "rm_datelogic_detail":
        core = "Detail"
    elif base == "rm_datelogic_datetime":
        core = "DateTimeNative"
    elif base == "rm_datelogic_difference":
        core = "DifferenceNative"
    elif base.startswith("rm_datelogic_"):
        return "nint" + "*" * max(stars - 1, 0)
    elif base == "uint8_t":
        core = "byte"
    else:
        core = CSTYPE[base]
    return core + "*" * stars


def c_base(p):
    return p.replace("*", " ").replace("const ", " ").split()[0]


class Parts:
    """The lists that one method is built from; each add_* method handles one argument kind."""

    def __init__(self, fname, raw, params):
        self.fname, self.params = fname, params
        self.by_raw = dict(zip(raw, params))
        self.required, self.optional, self.preps = [], [], []
        self.fixed, self.call, self.outs, self.locals_ = [], [], [], []
        self.retry = None
        self.n = 0

    def add(self, kind, name):
        self.n += 1
        pid = ident(name)
        base = kind.split(":")[0]
        handlers = {
            "text_in": self.add_text_in,
            "ints_in": self.add_ints_in,
            "dt_in": self.add_dt_in,
            "diff_in": self.add_diff_in,
            "handle_in": self.add_handle_in,
            "num_in": self.add_num_in,
            "text_out": self.add_list_out,
            "dt_list_out": self.add_list_out,
        }
        handler = handlers.get(base)
        if handler is None:
            self.add_out(kind, name)
        else:
            handler(kind, name, pid)

    def add_text_in(self, kind, name, pid):
        n = self.n
        self.required.append(f"string {pid}")
        self.preps.append(f'byte[] t{n} = Core.Utf8({pid}, "{name}", out int n{n});')
        self.fixed.append(f"byte* p{n} = t{n}")
        self.call += [f"p{n}", f"(nuint)n{n}"]

    def add_ints_in(self, kind, name, pid):
        n = self.n
        self.required.append(f"long[] {pid}")
        self.preps.append(f'long[] a{n} = Core.Pad({pid}, "{name}");')
        self.fixed.append(f"long* p{n} = a{n}")
        self.call += [f"p{n}", f"(nuint){pid}.Length"]

    def add_dt_in(self, kind, name, pid):
        n = self.n
        if name in ("now", "today"):
            self.optional.append(f"DateTimeValue? {pid} = null")
            self.preps.append(
                f"DateTimeNative d{n} = Core.ToNative(Core.Clock({pid}));"
            )
        else:
            self.required.append(f"DateTimeValue {pid}")
            self.preps.append(f"DateTimeNative d{n} = Core.ToNative({pid});")
        self.call.append(f"&d{n}")

    def add_diff_in(self, kind, name, pid):
        n = self.n
        self.required.append(f"DifferenceValue {pid}")
        self.preps.append(f"DifferenceNative f{n} = Core.ToNative({pid});")
        self.call.append(f"&f{n}")

    def add_handle_in(self, kind, name, pid):
        cls = gp.handle_class(self.fname, name, self.params)
        self.required.append(f"{cls} {pid}")
        self.call.append(f'Core.Pointer({pid}, "{name}")')

    def add_num_in(self, kind, name, pid):
        ct = kind.split(":")[1]
        self.required.append(f"{PUBLIC[ct]} {pid}")
        self.call.append(f"(nuint){pid}" if ct == "size_t" else pid)

    def add_list_out(self, kind, name, pid):
        if kind.split(":")[0] == "text_out":
            self.retry = "text"
            self.locals_.append("byte[] buf = new byte[256];")
            self.outs.append(("string", "Text", "Core.Text(buf, need)"))
        else:
            self.retry = "dates"
            self.locals_.append("DateTimeNative[] buf = new DateTimeNative[16];")
            self.outs.append(("DateTimeValue[]", "Dates", "Core.Dates(buf, need)"))
        self.call += ["pb", "(nuint)buf.Length", "&need"]

    def add_out(self, kind, name):
        n = self.n
        nm = pascal(name) if name != "out" else "Value"
        if kind.startswith("num_out") and name == "out" and self.fname in ARRAYS:
            length, ct = ARRAYS[self.fname]
            self.locals_.append(f"{CSTYPE[ct]}[] o{n} = new {CSTYPE[ct]}[{length}];")
            self.fixed.append(f"{CSTYPE[ct]}* q{n} = o{n}")
            self.outs.append((f"{CSTYPE[ct]}[]", "Values", f"o{n}"))
            self.call.append(f"q{n}")
            return
        fixed_kinds = {
            "dt_out": ("DateTimeNative", "DateTimeValue", f"Core.FromNative(o{n})"),
            "diff_out": (
                "DifferenceNative",
                "DifferenceValue",
                f"Core.FromNative(o{n})",
            ),
        }
        if kind in fixed_kinds:
            native, public, conv = fixed_kinds[kind]
            self.locals_.append(f"{native} o{n};")
            self.outs.append((public, nm, conv))
        else:
            self.add_scalar_out(kind, name, nm)
        self.call.append(f"&o{n}")

    def add_scalar_out(self, kind, name, nm):
        n = self.n
        if kind == "handle_out":
            cls = gp.HANDLES[name]
            self.locals_.append(f"nint o{n};")
            self.outs.append((cls, cls, f"new {cls}(o{n})"))
            return
        ct = c_base(self.by_raw.get(name, ""))
        self.locals_.append(f"{CSTYPE[ct]} o{n};")
        if kind == "bool_out":
            self.outs.append(("bool", nm, f"o{n} != 0"))
        else:
            conv = f"(ulong)o{n}" if ct == "size_t" else f"o{n}"
            self.outs.append((PUBLIC[ct], nm, conv))


def result_type(method, outs):
    """(C# return type, result record text or None)."""
    if not outs:
        return "void", None
    if len(outs) == 1:
        return outs[0][0], None
    seen, fields = {}, []
    for t, nm, _ in outs:
        seen[nm] = seen.get(nm, 0) + 1
        fields.append(f"{t} {nm}{seen[nm] if seen[nm] > 1 else ''}")
    ret = f"{method}Result"
    return ret, f"public readonly record struct {ret}({', '.join(fields)});\n"


def call_lines(parts, field):
    """The body lines of a method: set-up, the native call (with a grow loop) and the error check."""
    retry = parts.retry
    body = ["    {"]
    body += [f"        {x}" for x in parts.preps + parts.locals_]
    if retry:
        body.append("        nuint need = 0;")
    body += ["        Detail detail;", "        int status;"]
    if retry:
        parts.fixed.append(
            "byte* pb = buf" if retry == "text" else "DateTimeNative* pb = buf"
        )
    invoke = f"status = Native.rm_datelogic_{parts.fname}({', '.join(parts.call)});"
    if parts.fixed:
        invoke = "".join(f"fixed ({f}) " for f in parts.fixed) + "{ " + invoke + " }"
    if retry:
        grow = "new byte[need]" if retry == "text" else "new DateTimeNative[need]"
        body += [
            "        for (;;)",
            "        {",
            f"            {invoke}",
            f"            if (status == 3 && need > (nuint)buf.Length) {{ buf = {grow}; continue; }}",
            "            break;",
            "        }",
        ]
    else:
        body.append(f"        {invoke}")
    body.append(f"        if (status != 0) throw Core.Fail(status, detail, {field});")
    return body


def build_function(fname, raw, spec, params):
    """The C# text of one method, its signature text and the result record (or None)."""
    method = pascal(fname)
    parts = Parts(fname, raw, params)
    for kind, name, _w in spec:
        parts.add(kind, name)
    parts.call.append("&detail")
    sig_args = ", ".join(parts.required + parts.optional)
    field = f"Args{method}"
    names = ", ".join(f'"{camel(r.removesuffix("_length"))}"' for r in raw[:-1])
    field_text = f"    private static readonly string[] {field} = [{names}];\n"
    if fname.endswith("_free"):
        cls = gp.handle_class(fname, "handle", params)
        text = f"    public static void {method}({cls} handle) => Core.Close(handle);\n"
        return text, f"void {method}({cls} handle)", None, field_text
    outs = parts.outs
    ret, record = result_type(method, outs)
    body = call_lines(parts, field)
    if ret != "void":
        value = (
            outs[0][2]
            if len(outs) == 1
            else f"new {ret}({', '.join(o[2] for o in outs)})"
        )
        body.append(f"        return {value};")
    body.append("    }")
    text = (
        f"    public static unsafe {ret} {method}({sig_args})\n"
        + "\n".join(body)
        + "\n"
    )
    return text, f"{ret} {method}({sig_args})", record, field_text


def generate():
    funcs = gp.build()
    natives, methods, records, fields, sigs = [], [], [], [], []
    for fname, raw, spec, params in funcs:
        decl = ", ".join(f"{native_type(p)} {nident(r)}" for p, r in zip(params, raw))
        natives.append(
            f'    [LibraryImport(Lib, EntryPoint = "rm_datelogic_{fname}")]\n'
            f"    internal static unsafe partial int rm_datelogic_{fname}({decl});\n"
        )
        text, sig, record, field = build_function(fname, raw, spec, params)
        methods.append(text)
        fields.append(field)
        sigs.append((fname, sig))
        if record:
            records.append(record)
    reasons = ", ".join(f'"{c}"' for c in gp.error_codes())
    out = [
        "// <auto-generated> Written by tools/gen_csharp.py; do not edit. </auto-generated>",
        "#nullable enable",
        "using System.Runtime.InteropServices;",
        "",
        "namespace Ricemath.Datelogic;",
        "",
        "#pragma warning disable CS1591",
        "",
        "internal static unsafe partial class Native",
        "{",
        '    internal const string Lib = "ricemath_datelogic_capi";',
        "",
        "\n".join(natives).rstrip("\n"),
        "}",
        "",
        *records,
        "public static unsafe partial class Datelogic",
        "{",
        f"    internal static readonly string[] Reasons = [{reasons}];",
        "",
        "\n".join(fields).rstrip("\n"),
        "",
        "\n".join(methods).rstrip("\n"),
        "}",
    ]
    return "\n".join(out) + "\n", sigs


MARK = gp.MARK
MARK2 = gp.MARK2


def main():
    check = "--check" in sys.argv
    code, sigs = generate()
    readme = README.read_text(encoding="utf-8") if README.exists() else ""
    new = readme
    if MARK[0] in readme:
        lines = [f"- `{s}`" for _, s in sigs]
        new = gp.splice(gp.splice(readme, MARK, lines), MARK2, gp.readme_unavailable())
    if check:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != code or new != readme:
            print(
                "gen_csharp: csharp/ is not equal to the generated text; run tools/gen_csharp.py"
            )
            return 1
        print(f"gen_csharp: {len(sigs)} functions, files are current")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(code, encoding="utf-8")
    if new != readme:
        README.write_text(new, encoding="utf-8")
    print(f"gen_csharp: {len(sigs)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
