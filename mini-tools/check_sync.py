"""Run the actual Rust save, WSGI API and JS client together in a temporary classroom."""

from contextlib import closing
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import threading
from wsgiref.simple_server import make_server

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from practice.domain import connect
from practice.server import Application


def run():
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "classroom.sqlite3"
        output = subprocess.check_output(
            ["cargo", "test", "--release", "--locked", "practice_fixture", "--", "--ignored", "--nocapture"],
            cwd=ROOT / "desktop", env=dict(os.environ, WORD_ARMY_FIXTURE=str(path)), text=True,
        )
        binding = re.search(r"WORD_ARMY_CODE=(\w{12})", output)[1]
        with closing(connect(path)) as db:
            # The duel records both the registered student and the opposite guest.
            classroom = db.execute("SELECT * FROM answers ORDER BY game_id,seq").fetchall()
            assert db.execute("SELECT count(*) FROM personal_answers").fetchone()[0] == 2
        # No fake login route or demo credentials exist in the shipped application.
        app = Application(path, authenticate=lambda code: "fixture:" + code)
        with make_server("127.0.0.1", 0, app) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                subprocess.run(["node", "mini-tools/check_sync.cjs", str(server.server_port), binding],
                               cwd=ROOT, check=True)
            finally:
                server.shutdown()
                thread.join()
        with closing(connect(path)) as db:
            assert db.execute("SELECT * FROM answers ORDER BY game_id,seq").fetchall() == classroom
            assert db.execute("SELECT count(*) FROM practice_answers").fetchone()[0] == 10
            assert db.execute("SELECT count(*) FROM practice_codes").fetchone()[0] == 0
            assert db.execute("SELECT sum(paid) FROM outfits").fetchone()[0] == 110
            assert db.execute("SELECT level FROM outfits WHERE slot=2 AND equipped=1").fetchone()[0] == 3
            assert db.execute("SELECT count(*) FROM practice_auto_medals").fetchone()[0] >= 1
        print("双端联调通过，已核对课堂与练习作答、余额、装备、成长勋章和重新登录。")


if __name__ == "__main__":
    run()
