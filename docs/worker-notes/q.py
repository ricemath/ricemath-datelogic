import json, subprocess, sys
# usage: q.py OP TEXT...   OP in parse, parse-time, parse-date; prints value and error
op = sys.argv[1]
for t in sys.argv[2:]:
    acts = [{"do": "new", "on": "d", "kind": "date"}, {"do": op, "on": "d", "args": [t]},
            {"do": "value", "on": "d"}, {"do": "error", "on": "d"}]
    msg = {"family": "scripted-cases", "requests": [{"op": "script.run", "zone": None, "actions": acts}]}
    out = subprocess.run(["target/debug/datelogic-adapter"], input=json.dumps(msg), capture_output=True, text=True, env={"TZ": "Etc/UTC"})
    print(t, "=>", [r.get("reply", r) for r in json.loads(out.stdout)["results"][0]["value"][1:]])
