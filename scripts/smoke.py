import json, urllib.request, urllib.error, uuid
from pathlib import Path
CONTRACT=json.loads((Path(__file__).resolve().parents[1]/"docs/openapi.json").read_text())
def validate(value,schema):
    if "$ref" in schema: schema=CONTRACT["components"]["schemas"][schema["$ref"].split("/")[-1]]
    kind=schema.get("type")
    if kind=="object":
        assert isinstance(value,dict)
        assert all(k in value for k in schema.get("required",[]))
        for k,v in value.items():
            if k in schema.get("properties",{}):validate(v,schema["properties"][k])
    elif kind=="array":
        assert isinstance(value,list)
        for item in value:validate(item,schema["items"])
    elif kind=="integer":assert isinstance(value,int) and not isinstance(value,bool)
    elif kind=="string":assert isinstance(value,str)
    if "enum" in schema:assert value in schema["enum"]
BASE = "http://127.0.0.1:8080"
def call(path, payload=None, expected=200, token=None):
    headers={"Content-Type":"application/json"}
    if token: headers["Authorization"]="Bearer "+token
    req=urllib.request.Request(BASE+path,data=json.dumps(payload).encode() if payload is not None else None,headers=headers)
    try: response=urllib.request.urlopen(req,timeout=15)
    except urllib.error.HTTPError as e: response=e
    body=json.load(response)
    assert response.code==expected,(response.code,body)
    if expected==200:
        method="post" if payload is not None else "get"
        schema=CONTRACT["paths"][path][method]["responses"]["200"]["content"]["application/json"]["schema"]
        validate(body,schema)
    return body
def register(role):
    email=f"{uuid.uuid4()}@example.test"
    payload=dict(email=email,password="Test-password-2026",role=role,name="Test account",city="Calama")
    result=call("/v1/auth/register",payload)
    return result["token"],payload
call("/health")
call("/ready")
call("/v1/jobs",expected=401)
company,c=register("company")
guard,g=register("guard")
call("/v1/guards",token=company)
call("/v1/jobs",token=guard)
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
