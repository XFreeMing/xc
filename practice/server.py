"""WSGI app for one classroom database. Expose only /v1 over an HTTPS reverse proxy."""

import argparse
from contextlib import closing
from hashlib import sha256
from http import HTTPStatus
import json
import os
from pathlib import Path
import re
import secrets
import sqlite3
import sys
import time
from urllib.parse import urlencode
from urllib.request import urlopen
from wsgiref.simple_server import make_server

from .domain import Problem, action, connect


def exchange(code):
    appid = os.getenv("WX_APPID")
    secret = os.getenv("WX_APPSECRET")
    if not appid or not secret:
        raise Problem("课堂服务尚未配置微信登录", 503)
    query = urlencode(dict(appid=appid, secret=secret, js_code=code, grant_type="authorization_code"))
    try:
        with urlopen("https://api.weixin.qq.com/sns/jscode2session?" + query, timeout=6) as response:
            data = json.load(response)
    except (OSError, ValueError):
        # Do not log a URL containing the secret or a response containing session keys.
        raise Problem("微信登录暂时不可用，请稍后重试", 502) from None
    if not isinstance(data, dict) or data.get("errcode") or not data.get("openid") or not data.get("session_key"):
        raise Problem("微信身份验证未通过，请重新登录", 401)
    return appid + ":" + data["openid"]


def digest(value):
    return sha256(value.encode("utf8")).digest()


def login(db, identity, binding):
    now = int(time.time())
    row = db.execute("SELECT player_id FROM practice_bindings WHERE openid=?", (identity,)).fetchone()
    if binding:
        if not isinstance(binding, str):
            raise Problem("请检查绑定码")
        code = re.sub(r"[\s-]", "", binding).upper()
        if not re.fullmatch("[A-HJ-NP-Z2-9]{12}", code):
            raise Problem("请检查 12 位绑定码")
        student = db.execute("SELECT player_id FROM practice_codes WHERE code=? AND expires>?", (code, now)).fetchone()
        if not student:
            raise Problem("绑定码已使用、过期或输入有误")
        if row or db.execute("SELECT 1 FROM practice_bindings WHERE player_id=?", (student[0],)).fetchone():
            raise Problem("已有关联档案，请先由老师解除原绑定", 409)
        pid = student[0]
        db.execute("INSERT INTO practice_bindings(player_id,openid) VALUES(?,?)", (pid, identity))
        db.execute("DELETE FROM practice_codes WHERE player_id=?", (pid,))
    elif row:
        pid = row[0]
    else:
        raise Problem("这个微信还没有绑定课堂档案", 403)
    token = secrets.token_urlsafe(32)
    db.execute("DELETE FROM practice_sessions WHERE player_id=? OR expires<=?", (pid, now))
    db.execute("INSERT INTO practice_sessions VALUES(?,?,?)", (digest(token), pid, now + 7200))
    return dict(token=token, profile=action(db, pid, "profile", {}))


class Application:
    def __init__(self, path, authenticate=exchange):
        self.path = path
        self.authenticate = authenticate
        with closing(connect(path)):
            pass

    def request(self, env):
        op = env.get("PATH_INFO", "").removeprefix("/v1/")
        if op not in ("login", "profile", "begin", "answer", "dress", "loadout"):
            raise Problem("未知操作", 404)
        if env.get("REQUEST_METHOD") != "POST":
            raise Problem("请求方式有误", 405)
        if env.get("CONTENT_TYPE", "").split(";")[0].strip().lower() != "application/json":
            raise Problem("请求格式有误", 415)
        try:
            size = int(env["CONTENT_LENGTH"])
            if not 0 < size <= 2048:
                raise Problem("请求长度有误", 413)
            body = json.loads(env["wsgi.input"].read(size))
        except (ValueError, KeyError, RecursionError):
            raise Problem("请求格式有误") from None
        if not isinstance(body, dict):
            raise Problem("请求格式有误")
        if op == "login":
            code = body.get("code")
            if not isinstance(code, str) or not code.isascii() or not 1 <= len(code) <= 256:
                raise Problem("请提供微信登录凭证")
            identity = self.authenticate(code)  # No DB locks while waiting for WeChat.
        else:
            token = env.get("HTTP_AUTHORIZATION", "")
            if not token.startswith("Bearer "):
                raise Problem("请先登录", 401)
        with closing(connect(self.path)) as db, db:
            db.execute("BEGIN IMMEDIATE")
            if op == "login":
                return login(db, identity, body.get("binding"))
            row = db.execute("SELECT player_id FROM practice_sessions WHERE digest=? AND expires>?",
                             (digest(token[7:]), int(time.time()))).fetchone()
            if not row:
                raise Problem("登录已失效，请重新连接课堂", 401)
            return dict(profile=action(db, row[0], op, body))

    def __call__(self, env, respond):
        try:
            result = self.request(env)
            status = HTTPStatus.OK
        except Problem as error:
            result, status = {"error": str(error)}, HTTPStatus(error.status)
        except sqlite3.OperationalError:
            result, status = {"error": "课堂存档暂时不可用，请稍后重试"}, HTTPStatus.SERVICE_UNAVAILABLE
        payload = json.dumps(result, ensure_ascii=False, separators=(",", ":")).encode("utf8")
        respond(f"{status.value} {status.phrase}", [
            ("Content-Type", "application/json; charset=utf-8"), ("Cache-Control", "no-store"),
            ("Content-Length", str(len(payload))),
        ])
        return [payload]


def database():
    if os.getenv("WORD_ARMY_DB"):
        return Path(os.environ["WORD_ARMY_DB"]).expanduser()
    if sys.platform == "darwin":
        base = Path.home() / "Library/Application Support"
    elif sys.platform == "win32":
        base = Path(os.environ["LOCALAPPDATA"])
    else:
        raise SystemExit("请设置 WORD_ARMY_DB 指向桌面课堂的 classroom.sqlite3")
    return base / "WordArmy/classroom.sqlite3"


def create_app():
    if not os.getenv("WX_APPID") or not os.getenv("WX_APPSECRET"):
        raise SystemExit("请在服务端设置 WX_APPID、WX_APPSECRET")
    try:
        return Application(database())
    except sqlite3.Error:
        raise SystemExit("请先启动新版课堂创建学生，核对 WORD_ARMY_DB 路径、存档版本和权限") from None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    with make_server("127.0.0.1", args.port, create_app()) as server:
        print(f"课堂同步调试服务 http://127.0.0.1:{args.port}/v1")
        server.serve_forever()
