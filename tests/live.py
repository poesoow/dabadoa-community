"""Loopback integration checks. Pass the path of the compiled CLI."""
import csv
import json
from pathlib import Path
import subprocess
import sys
import socket
import struct
import tempfile
import time
import urllib.request

binary = str(Path(sys.argv[1]).resolve(strict=True))
local = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def launch(*args):
    return subprocess.Popen([binary, *args], cwd=work, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")


def stop(p):
    if p.poll() is None:
        p.terminate()
    p.wait(timeout=5)
    p.stdout.close()


def samples(url, predicate):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        with local.open(url + "samples", timeout=4) as response:
            data = json.load(response)
        if predicate(data):
            return data
        time.sleep(0.15)
    raise AssertionError(data)


with tempfile.TemporaryDirectory() as work:
    for args in [("1", "6", "0", "uint16", "AB"),
                 ("1", "3", "65535", "float32", "ABCD"),
                 ("1", "3", "0", "uint16", "CDAB")]:
        bad = subprocess.run([binary, "monitor", "127.0.0.1:1", *args, "1", "0", "500", "0", "1"],
                             cwd=work, capture_output=True, timeout=5)
        assert bad.returncode != 0
    assert not (Path(work) / "logs").exists()

    # Independent reference peer. Check the actual request, including a non-default unit.
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen()
        listener.settimeout(5)
        target = "127.0.0.1:" + str(listener.getsockname()[1])
        reader = launch("monitor", target, "17", "4", "321", "float32", "CDAB", "2", "-1", "500", "0", "1")
        try:
            with listener.accept()[0] as peer:
                peer.settimeout(3)
                with peer.makefile("rb") as stream:
                    assert stream.read(12) == struct.pack(">HHHBBHH", 1, 0, 6, 17, 4, 321, 2)
                peer.sendall(bytes.fromhex("0001 0000 0007 11"))
                time.sleep(0.04)
                peer.sendall(bytes.fromhex("04 04 0000 41cc"))
            assert "value=50" in reader.communicate(timeout=5)[0]
            assert reader.returncode == 0
        finally:
            stop(reader)

    plc = launch("simulate", "0")
    try:
        address = plc.stdout.readline().split()[1]
        exception = subprocess.run([binary, "monitor", address, "1", "3", "9", "uint16",
                                    "AB", "1", "0", "500", "0", "1"],
                                   cwd=work, capture_output=True, timeout=6)
        assert exception.returncode != 0 and b"exception 0x02" in exception.stderr
        for fc, reg, kind, order, scale, expected in [
                ("3", "0", "uint16", "AB", "0.1", (23, 28)),
                ("4", "1", "uint16", "AB", "0.01", (5, 7)),
                ("3", "2", "float32", "ABCD", "1", (23, 28)),
                ("4", "4", "int16", "AB", "1", (-15, -15))]:
            result = subprocess.run([binary, "monitor", address, "1", fc, reg, kind,
                                     order, scale, "0", "500", "0", "1"],
                                    cwd=work, capture_output=True, text=True, check=True, timeout=6)
            value = float(result.stdout.split("value=")[1])
            assert expected[0] <= value <= expected[1]
        reader = launch("monitor", address, "1", "3", "0", "uint16", "AB", "0.1", "0", "500", "0")
        try:
            url = reader.stdout.readline().split()[1]
            good = samples(url, lambda x: x["sequence"] >= 2)
            assert good["errors"] == 0
            stop(plc)
            failed = samples(url, lambda x: x["errors"] >= 1)
            assert failed["points"][-1][1:] == [None, None]
            plc = launch("simulate", address.split(":")[1])
            assert address in plc.stdout.readline()
            restored = samples(url, lambda x: x["points"][-1][1] is not None)
            assert restored["sequence"] > failed["sequence"]
            path = Path(work) / "logs" / restored["info"]["file"]
            with path.open(newline="", encoding="utf-8") as f:
                rows = list(csv.DictReader(f))
            assert rows[0]["status"] == rows[-1]["status"] == "ok"
            assert any(row["status"] == "error" and row["value"] == "" for row in rows)
            assert all(len(row) == 14 and None not in row for row in rows)
            assert [int(row["sequence"]) for row in rows] == list(range(1,len(rows)+1))
            print("PASS: FC03/04, invalid configuration, reconnect, live history and CSV")
        finally:
            stop(reader)
    finally:
        stop(plc)
