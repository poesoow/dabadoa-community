"""Run against a locally built binary only. Optional second argument = soak seconds."""
import csv
import json
import math
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import urllib.request
import urllib.error

binary = str(Path(sys.argv[1]).resolve(strict=True))
duration = int(sys.argv[2]) if len(sys.argv) > 2 else 5
stress = sys.argv[3:] == ['--max-tags']
client = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def launch(*args):
    p = subprocess.Popen([binary, *args], cwd=work, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         text=True, encoding="utf8", errors="replace")
    processes.append(p)
    line = p.stdout.readline()
    if not line.startswith(("Simulator ", "Community ")):
        raise RuntimeError(line)
    return p, line.split()[1]


def stop(p):
    if p.poll() is None:
        p.terminate()
    p.wait(timeout=5)
    p.stdout.close()


def call(path="state", body=None, code=200, origin=None):
    headers = {"Content-Type": "application/json", "Origin": origin or url.rstrip("/")}
    req = urllib.request.Request(url+path, None if body is None else json.dumps(body).encode(), headers)
    try:
        response = client.open(req, timeout=8)
    except urllib.error.HTTPError as e:
        response = e
    with response:
        assert response.status == code, (path, response.status, response.read())
        if code == 200:
            return json.load(response)


def until(predicate):
    deadline = time.monotonic() + (150 if stress else 15)
    while time.monotonic() < deadline:
        state = call()
        if predicate(state):
            return state
        time.sleep(.1)
    raise AssertionError(str(state)[-300:])


def finish():
    call("stop", {})
    state = until(lambda v: not v["running"])
    assert not state["loggingError"]
    with (work / "logs" / state["file"]).open(encoding="utf-8-sig", newline="") as f:
        rows = list(csv.DictReader(f))
    size = len(state["config"]["tags"])
    assert len(rows) == size * state["cycles"]
    for i, r in enumerate(rows):
        assert int(r["cycle"]) == i // size + 1
        assert r["name"] == state["config"]["tags"][i % size]["name"]
        if r["status"] == "ok":
            assert math.isclose(float(r["value"]), float(r["raw"]) * float(r["scale"]) + float(r["offset"]))
        else:
            assert r["value"] == r["raw"] == ""
    return state, rows


def tag(name, address, kind, order, scale, fc=3):
    return dict(name=name, address=address, kind=kind, order=order, scale=scale, offset=0, fc=fc, suffix="")


def run():
    global url
    server, url = launch("web", "0")
    plc, endpoint = launch("simulate", "0")
    port = int(endpoint.split(":")[1])
    tags = [tag("온도", 0, "uint16", "AB", .1), tag("pressure", 1, "uint16", "AB", .01, 4),
            tag("float", 2, "float32", "ABCD", 1), tag("signed", 4, "int16", "AB", 1, 4)]
    conf = dict(mode="tcp", ip="127.0.0.1", port=port, unit=1, ms=1000, tags=tags)
    try:
        call("start", conf, 404, "https://example.org")
    except ConnectionResetError:
        # Windows may close a rejected request before its body arrives.
        pass
    for diff in [dict(ip="203.0.113.1"), dict(ms=20), dict(tags=[]), dict(tags=tags*5),
                 dict(tags=tags*2), dict(tags=[dict(tags[0],fc=6)]), dict(tags=[dict(tags[0],name="=1")]),
                 dict(tags=[dict(tags[2],address=65535)])]:
        call("start", conf | diff, 400)
    assert not call()["running"]
    call("start", conf | dict(mode="demo", tags=[dict(tags[0],address=8),tags[3]], ms=500))
    until(lambda s:s["cycles"]>=2)
    state, rows = finish()
    assert [r["status"] for r in rows[:2]] == ["exception","ok"]
    assert float(rows[1]["value"]) == -15
    call("start", conf | dict(ms=500))
    call("start", conf, 400)
    until(lambda s:s["cycles"]>=2)
    stop(plc)
    until(lambda s:s["failures"] >= (120 if stress else 12))
    before = time.monotonic()
    plc, endpoint2 = launch("simulate", str(port))
    assert endpoint == endpoint2
    restored = until(lambda s:all(r[3]=="ok" for r in s["history"][-1]))
    recovery = time.monotonic()-before
    state, rows = finish()
    assert state["failures"] == sum(r["status"]!="ok" for r in rows)
    assert rows[0]["status"] == rows[-1]["status"] == "ok"
    assert any(r["status"]=="connection" for r in rows)
    print("RECOVERY",round(recovery,3),"s",state["failures"],"affected rows",state["file"],flush=True)
    if stress:
        conf.update(ms=500, tags=[dict(t, name=f"{t['name']} {i+1}") for i in range(4) for t in tags])
    start = time.monotonic()
    call("start", conf)
    until(lambda s:s["cycles"]>=1)
    while time.monotonic()-start < duration:
        time.sleep(min(60, max(.1,duration-(time.monotonic()-start))))
        state=call()
        print("SOAK",round(time.monotonic()-start,1),"s",state["cycles"],"cycles",state["failures"],"errors",flush=True)
        assert state["running"] and state["failures"]==0
    state, rows=finish()
    assert state["cycles"] >= duration * 1000 / conf["ms"] * .95
    assert len(state["history"])==min(300,state["cycles"])
    assert all(float(r["value"])==-15 for r in rows[3::4])
    assert all(23<=float(r["value"])<=28 for r in rows[0::4]+rows[2::4])
    assert all(5<=float(r["value"])<=7 for r in rows[1::4])
    print("PASS",len(rows),"rows",state["file"],flush=True)


processes = []
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp) if duration < 60 else Path.cwd()
    try:
        run()
    finally:
        for process in processes[::-1]:
            stop(process)
