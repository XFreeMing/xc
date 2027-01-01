#!/bin/bash
set -e
cd "$(dirname "$0")"

if command -v uv >/dev/null; then
    python_bin=$(uv run --locked python -c 'import sys; print(sys.executable)')
elif [ -x .venv/bin/python ]; then
    python_bin=.venv/bin/python
elif command -v python3 >/dev/null; then
    python_bin=python3
else
    python_bin=python
fi

# 初始化数据库并导入数据
"$python_bin" database.py

# 后台启动时跳过首次运行的邮箱提示
nohup "$python_bin" -m streamlit run app.py --server.port 7863 --server.showEmailPrompt false \
    </dev/null >streamlit.log 2>&1 &
echo "Streamlit 正在启动，访问 http://localhost:7863 （PID $!，日志 streamlit.log）"
