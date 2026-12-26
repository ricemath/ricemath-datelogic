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
CSTYPE = {"int64_t": "long", "int32_t": "int", "uint32_t": "uint", "size_t": "nuint", "double": "double"}
PUBLIC = {"int64_t": "long", "int32_t": "int", "uint32_t": "uint", "size_t": "ulong", "double": "double"}
KEYWORDS = {
    "from", "function", "out", "ref", "params", "string", "object", "event", "base", "in", "is", "as",
    "checked", "default", "fixed", "lock", "operator", "namespace", "new", "return", "this", "to", "value",
}  # fmt: skip
HANDLE_NATIVE = {"settings": "Settings", "recurrence": "Recurrence", "datevalue": "DateValue"}
HANDLE_NATIVE["business_calendar"] = "BusinessCalendar"


def array_outputs():
    """{C function name without prefix: (length, C type)} for the outputs that the header calls an array."""
    text = gp.HEADER.read_text(encoding="utf-8")
    found = {}
    for m in re.finditer(r"an array of (\d+) `(\w+)`[^/]*\*/\s*int32_t rm_datelogic_(\w+)\(", text):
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


def build_function(fname, raw, spec, params):
    """The C# text of one method, its signature text and the result record (or None)."""
    method = pascal(fname)
    by_raw = dict(zip(raw, params))
    required, optional, preps, fixed, call, outs, locals_ = [], [], [], [], [], [], []
    retry = None
    n = 0
    for kind, name, _w in spec:
        n += 1
        pid = ident(name)
        if kind == "text_in":
            required.append(f"string {pid}")
            preps.append(f'byte[] t{n} = Core.Utf8({pid}, "{name}", out int n{n});')
            fixed.append(f"byte* p{n} = t{n}")
            call += [f"p{n}", f"(nuint)n{n}"]
        elif kind == "ints_in":
            required.append(f"long[] {pid}")
            preps.append(f'long[] a{n} = Core.Pad({pid}, "{name}");')
            fixed.append(f"long* p{n} = a{n}")
            call += [f"p{n}", f"(nuint){pid}.Length"]
        elif kind == "dt_in":
            if name in ("now", "today"):
                optional.append(f"DateTimeValue? {pid} = null")
                preps.append(f"DateTimeNative d{n} = Core.ToNative(Core.Clock({pid}));")
            else:
                required.append(f"DateTimeValue {pid}")
                preps.append(f"DateTimeNative d{n} = Core.ToNative({pid});")
            call.append(f"&d{n}")
        elif kind == "diff_in":
            required.append(f"DifferenceValue {pid}")
            preps.append(f"DifferenceNative f{n} = Core.ToNative({pid});")
            call.append(f"&f{n}")
        elif kind == "handle_in":
            cls = gp.handle_class(fname, name, params)
            required.append(f"{cls} {pid}")
            call.append(f'Core.Pointer({pid}, "{name}")')
        elif kind.startswith("num_in"):
            ct = kind.split(":")[1]
            required.append(f"{PUBLIC[ct]} {pid}")
            call.append(f"(nuint){pid}" if ct == "size_t" else pid)
        elif kind == "text_out":
            retry = "text"
            locals_.append("byte[] buf = new byte[256];")
            call += ["pb", "(nuint)buf.Length", "&need"]
            outs.append(("string", "Text", "Core.Text(buf, need)"))
        elif kind == "dt_list_out":
            retry = "dates"
            locals_.append("DateTimeNative[] buf = new DateTimeNative[16];")
            call += ["pb", "(nuint)buf.Length", "&need"]
            outs.append(("DateTimeValue[]", "Dates", "Core.Dates(buf, need)"))
        else:
            p = by_raw.get(name, "")
            nm = pascal(name) if name != "out" else "Value"
            if kind.startswith("num_out") and name == "out" and fname in ARRAYS:
                length, ct = ARRAYS[fname]
                locals_.append(f"{CSTYPE[ct]}[] o{n} = new {CSTYPE[ct]}[{length}];")
                fixed.append(f"{CSTYPE[ct]}* q{n} = o{n}")
                outs.append((f"{CSTYPE[ct]}[]", "Values", f"o{n}"))
                call.append(f"q{n}")
                continue
            if kind == "dt_out":
                locals_.append(f"DateTimeNative o{n};")
                outs.append(("DateTimeValue", nm, f"Core.FromNative(o{n})"))
            elif kind == "diff_out":
                locals_.append(f"DifferenceNative o{n};")
                outs.append(("DifferenceValue", nm, f"Core.FromNative(o{n})"))
            elif kind == "handle_out":
                cls = gp.HANDLES[name]
                locals_.append(f"nint o{n};")
                outs.append((cls, cls, f"new {cls}(o{n})"))
            elif kind == "bool_out":
                locals_.append(f"{CSTYPE[c_base(p)]} o{n};")
                outs.append(("bool", nm, f"o{n} != 0"))
            else:
                ct = c_base(p)
                locals_.append(f"{CSTYPE[ct]} o{n};")
                conv = f"(ulong)o{n}" if ct == "size_t" else f"o{n}"
                outs.append((PUBLIC[ct], nm, conv))
            call.append(f"&o{n}")
    call.append("&detail")
    sig_args = ", ".join(required + optional)
    field = f"Args{method}"
    names = ", ".join(f'"{camel(r.removesuffix("_length"))}"' for r in raw[:-1])
    if fname.endswith("_free"):
        cls = gp.handle_class(fname, "handle", params)
        text = f"    public static void {method}({cls} handle) => Core.Close(handle);\n"
        return text, f"void {method}({cls} handle)", None, f"    private static readonly string[] {field} = [{names}];\n"
    record = None
    if not outs:
        ret = "void"
    elif len(outs) == 1:
        ret = outs[0][0]
    else:
        seen, fields = {}, []
        for t, nm, _ in outs:
            seen[nm] = seen.get(nm, 0) + 1
            fields.append(f"{t} {nm}{seen[nm] if seen[nm] > 1 else ''}")
        ret = f"{method}Result"
        record = f"public readonly record struct {ret}({', '.join(fields)});\n"
    body = ["    {"]
    body += [f"        {x}" for x in preps + locals_]
    if retry:
        body.append("        nuint need = 0;")
    body += ["        Detail detail;", "        int status;"]
    if retry:
        fixed.append("byte* pb = buf" if retry == "text" else "DateTimeNative* pb = buf")
    invoke = f"status = Native.rm_datelogic_{fname}({', '.join(call)});"
    if fixed:
        invoke = "".join(f"fixed ({f}) " for f in fixed) + "{ " + invoke + " }"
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
    if ret != "void":
        value = outs[0][2] if len(outs) == 1 else f"new {ret}({', '.join(o[2] for o in outs)})"
        body.append(f"        return {value};")
    body.append("    }")
    text = f"    public static unsafe {ret} {method}({sig_args})\n" + "\n".join(body) + "\n"
    return (
        text,
        f"{ret} {method}({sig_args})",
        record,
        f"    private static readonly string[] {field} = [{names}];\n",
    )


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
            print("gen_csharp: csharp/ is not equal to the generated text; run tools/gen_csharp.py")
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
