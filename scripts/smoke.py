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
    elif kind=="boolean":assert isinstance(value,bool)
    if "enum" in schema:assert value in schema["enum"]
BASE = "http://127.0.0.1:8080"
def call(path, payload=None, expected=200, token=None):
    headers={"Content-Type":"application/json"}
    if token: headers["Authorization"]="Bearer "+token
    req=urllib.request.Request(BASE+path,data=json.dumps(payload).encode() if payload is not None else None,headers=headers)
    try: response=urllib.request.urlopen(req,timeout=15)
    except urllib.error.HTTPError as e: response=e
    raw=response.read().decode()
    try: body=json.loads(raw)
    except json.JSONDecodeError: body=raw
    assert response.code==expected,(response.code,body)
    if expected==200:
        method="post" if payload is not None else "get"
        contract_path=path.split("?")[0]
        if contract_path.endswith("/status"):contract_path="/v1/applications/{id}/status"
        schema=CONTRACT["paths"][contract_path][method]["responses"]["200"]["content"]["application/json"]["schema"]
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
aid=call("/v1/applications",dict(job_id=jid),token=guard)["id"]
call("/v1/applications",dict(job_id=jid),409,guard)
assert len(call("/v1/applications",token=company))==1
assert len(call("/v1/applications",token=guard))==1
assert call("/v1/applications",token=other)==[]

status_path=f"/v1/applications/{aid}/status"
call(status_path,dict(status="Entrevista",version=0),404,other)
call(status_path,dict(status="Entrevista",version=0),400,guard)
assert call(status_path,dict(status="Entrevista",version=0),token=company)["version"]==1
call(status_path,dict(status="Documentación",version=0),409,company)
call(status_path,dict(status="Documentación",version=1),token=company)
call(status_path,dict(status="Retirada",version=2),token=guard)
call(status_path,dict(status="Entrevista",version=3),400,company)
assert call("/v1/applications",token=company)[0]["status"]=="Retirada"
profile=call("/v1/profile",token=guard)
assert profile["name"]==g["name"]
call("/v1/profile",expected=403,token=company)
updated=dict(name="Perfil actualizado",city="Ciudad-"+str(uuid.uuid4()),shift="Noche",experience=7,available=False,bio="Control de accesos")
call("/v1/profile",updated,token=guard)
assert call("/v1/profile",token=guard)["city"]==updated["city"]
call("/v1/profile",dict(updated,experience=-1),400,guard)
call("/v1/profile",dict(updated,user_id=1),422,guard)
city_query=urllib.parse.quote(updated["city"])
found=call("/v1/guards?city="+city_query,token=company)
assert len(found)==1 and found[0]["id"]==profile["id"]
assert call("/v1/guards?city="+city_query+"&available=true",token=company)==[]
page=call("/v1/guards?limit=1",token=company)
next_page=call("/v1/guards?limit=1&after="+str(page[-1]["id"]),token=company)
assert next_page and next_page[0]["id"]>page[0]["id"]
call("/v1/guards?limit=101",expected=400,token=company)

call("/v1/auth/logout",{},token=guard)
call("/v1/jobs",expected=401,token=guard)
print("PASS: register/login, role enforcement, isolation, validation, duplicates, session revocation")
