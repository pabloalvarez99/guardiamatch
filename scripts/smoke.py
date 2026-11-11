import json, urllib.request, urllib.error
BASE = "http://127.0.0.1:8080"
def call(path, payload=None, expected=200):
    request=urllib.request.Request(BASE+path, data=json.dumps(payload).encode() if payload else None, headers={"Content-Type":"application/json"})
    try:
        response=urllib.request.urlopen(request)
    except urllib.error.HTTPError as e:
        response=e
    assert response.code==expected, (response.code, response.read())
    return json.load(response)
assert call("/health")["status"]=="ok"
guards=call("/v1/guards")
assert guards
call("/v1/jobs",{"title":" ","city":"Calama","shift":"Día","salary":1},400)
job=call("/v1/jobs",{"title":"Smoke test demo","city":"Calama","shift":"Día","salary":800000})
payload={"guard_id":guards[0]["id"],"job_id":job["id"]}
call("/v1/applications",payload)
call("/v1/applications",payload,409)
call("/v1/applications",{"guard_id":99999999,"job_id":job["id"]},400)
assert any(a["title"]=="Smoke test demo" for a in call("/v1/applications"))
print("PASS: health, DB reads/writes, validation, foreign keys and duplicate protection")
