import json,sys,subprocess
clock,zone=sys.argv[1],sys.argv[2]
acts=[["read",t] for t in sys.argv[3:]]
req={"family":"edge-parsing","requests":[{"op":"text.session","settings":[["RestoreDefaults","1"],["FixedClock",clock.replace(' ','-')+","+zone]],"actions":acts}]}
out=json.loads(subprocess.run(["target/debug/datelogic-adapter"],input=json.dumps(req),capture_output=True,text=True).stdout)
for t,r in zip(sys.argv[3:],out["results"][0]["value"]["results"]): print(t,"=>",r)
