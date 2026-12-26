import json, re, subprocess, sys, glob
BIN = "target/debug/datelogic-adapter"
def run(zone, actions):
    msg = {"family": "scripted-cases", "requests": [{"op": "script.run", "zone": zone, "actions": actions}]}
    out = subprocess.run([BIN], input=json.dumps(msg), capture_output=True, text=True, env={"TZ": "Etc/UTC", "PATH": "/usr/bin"})
    return json.loads(out.stdout)["results"][0]["value"]
pat = sys.argv[1] if len(sys.argv) > 1 else ""
for f in sorted(glob.glob("spec/features/reading-more/*.feature")):
    scen = None
    for line in open(f):
        line = line.strip()
        if line.startswith("Scenario:"):
            scen = {"title": line, "zone": None, "actions": [], "checks": []}
            if pat in line: pass
            allsc = globals().setdefault("ALL", []); allsc.append(scen)
        elif scen is not None and line:
            s = scen
            m = re.match(r'(?:Given|When|Then|And) the local zone "([^"]+)"', line)
            if m: s["zone"] = m.group(1); continue
            m = re.match(r'(?:Given|When|And) a (date|duration|recurrence) "(\w+)"', line)
            if m: s["actions"].append({"do": "new", "on": m.group(2), "kind": m.group(1)}); continue
            m = re.match(r'(?:Given|And) the definitions (\[.*\])', line)
            if m: s["actions"].append({"do": "define", "text": "\n".join(json.loads(m.group(1)))}); continue
            m = re.match(r'(?:Given|And) the one-call functions', line)
            if m: s["actions"].append({"do": "functions"}); continue
            m = re.match(r'(?:When|And|Then) "(\w+)" does "([\w-]+)"(?: with (\[.*\]))?$', line)
            if m: s["actions"].append({"do": m.group(2), "on": m.group(1), "args": json.loads(m.group(3)) if m.group(3) else []}); continue
            m = re.match(r'(?:Then|And) "(\w+)" answers "([\w-]+)"(?: with (\[.*?\]))? as (.+)', line)
            if m:
                s["actions"].append({"do": m.group(2), "on": m.group(1), "args": json.loads(m.group(3)) if m.group(3) else []})
                s["checks"].append((len(s["actions"]) - 1, json.loads(m.group(4)), line)); continue
            m = re.match(r'(?:Then|And) "(\w+)" refuses "([\w-]+)"(?: with (\[.*\]))?', line)
            if m:
                s["actions"].append({"do": m.group(2), "on": m.group(1), "args": json.loads(m.group(3)) if m.group(3) else []})
                s["checks"].append((len(s["actions"]) - 1, "REJ", line)); continue
            m = re.match(r'(?:Then|And) the error of "(\w+)" is (".*")', line)
            if m:
                s["actions"].append({"do": "error", "on": m.group(1), "args": []})
                s["checks"].append((len(s["actions"]) - 1, json.loads(m.group(2)), line)); continue
            print("UNPARSED", line)
for s in ALL:
    if pat not in s["title"].upper().replace(" ", "") and pat not in s["title"]: continue
    res = run(s["zone"], s["actions"])
    bad = []
    for i, exp, line in s["checks"]:
        r = res[i]
        if exp == "REJ":
            ok = "rejected" in r
        else:
            ok = "rejected" not in r and r.get("reply") == exp
        if not ok: bad.append((line, r))
    if bad:
        print(s["title"])
        for line, r in bad: print("   ", line, "\n      GOT", r)
