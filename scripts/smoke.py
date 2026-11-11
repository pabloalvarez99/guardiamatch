import json, urllib.request, urllib.error, uuid
BASE = "http://127.0.0.1:8080"
def call(path, payload=None, expected=200, token=None):
    headers={"Content-Type":"application/json"}
    if token: headers["Authorization"]="Bearer "+token
    req=urllib.request.Request(BASE+path,data=json.dumps(payload).encode() if payload is not None else None,headers=headers)
    try: response=urllib.request.urlopen(req,timeout=15)
    except urllib.error.HTTPError as e: response=e
    body=json.load(response)
    assert response.code==expected,(response.code,body)
    return body
def register(role):
    email=f"{uuid.uuid4()}@example.test"
    payload=dict(email=email,password="Test-password-2026",role=role,name="Test account",city="Calama")
    result=call("/v1/auth/register",payload)
    return result["token"],payload
call("/v1/jobs",expected=401)
company,c=register("company")
guard,g=register("guard")
other,_=register("company")
call("/v1/auth/login",dict(email=g["email"],password="wrong-password"),401)
assert call("/v1/auth/login",dict(email=g["email"],password=g["password"]))["role"]=="guard"
call("/v1/auth/register",g,409)
job=dict(title="Smoke test",city="Calama",shift="Día",salary=800000)
call("/v1/jobs",job,403,guard)
call("/v1/jobs",dict(job,salary=-1),400,company)
jid=call("/v1/jobs",job,token=company)["id"]
call("/v1/applications",dict(job_id=jid),403,company)
call("/v1/applications",dict(job_id=jid),token=guard)
call("/v1/applications",dict(job_id=jid),409,guard)
assert len(call("/v1/applications",token=company))==1
assert len(call("/v1/applications",token=guard))==1
assert call("/v1/applications",token=other)==[]
call("/v1/auth/logout",{},token=guard)
call("/v1/jobs",expected=401,token=guard)
print("PASS: register/login, role enforcement, isolation, validation, duplicates, session revocation")
