# 同步百枚成长勋章

课堂版和微信小游戏沿用[原勋章册](../desktop/achievements/README.md)的 100 个编号、图案、三档目标和颁章词。

- **24 枚可自动核对。** 学生绑定后，服务按本人在课堂和小游戏里的有效作答顺序重算「试一步」。同一答最多触发一枚，优先认定订正、跨局重遇等具体表现。重复达成的同一枚只显示一次。撤销课堂答案后，下一次同步会重新核对自动勋章。
- **76 枚需要教师核对。** 69 枚需要作品、发言或合作等课堂见证。另有 7 枚需要事先约定可比较的两组题，包括 51、52、54、56、57、59、60 号。教师可在原勋章册按任意档颁发全部 100 枚，再导入课堂。
- **查看结果。** 学生在小游戏中同步档案后，老师在课堂版的「微信练习」点「刷新」。自动勋章以学生最近一次同步为准。已导入的教师颁章始终保留。试玩档案只保存在本机。

## 导入教师颁发的勋章

1. 打开新版课堂对战版，确认已有相应班级和学生。首次操作前，建议退出游戏并备份课堂数据库。
2. 打开「一字成军-百枚成长勋章.html」，点右上角学生名，选「备份全部」。备份含其他学生的个人记录，请保管在教师自己的电脑上。
3. 在仓库根目录运行下列命令，把勋章册中代号为「小河」的学生对应到「默认班级」里的「小满」。请先核对班级和学生，替换命令中的名称及文件路径。代号与课堂昵称相同时可省略 `--alias`。

macOS

```sh
uv run python -m practice.medals "$HOME/Library/Application Support/WordArmy/classroom.sqlite3" "$HOME/Downloads/百枚成长勋章-本机备份.json" --classroom 默认班级 --student 小满 --alias 小河
```

Windows PowerShell

```powershell
uv run python -m practice.medals "$env:LOCALAPPDATA\WordArmy\classroom.sqlite3" "$HOME\Downloads\百枚成长勋章-本机备份.json" --classroom 默认班级 --student 小满 --alias 小河
```

程序只向指定学生的课堂档案追加已获勋章的编号。三名示例学生、未达成的尝试、个人评语、代号和约定均留在原文件中。以后颁发新章可用新的备份重复导入，重复编号会自动跳过。原 HTML 仍独立保存，撤回旧记录不会删除已经导入的勋章。

## 维护与检查

小游戏内的目录和图集已经生成。更新原勋章册目录或图案后，在能加载 `sharp` 0.35 的 Node.js 环境中运行 `node mini-tools/medals.mjs`。保留既有编号和顺序。自动条件分别在 `practice/medals.py` 和 `wechat/awards.js` 中维护，运行以下命令检查每枚自动勋章、跨端结果、教师导入和同名学生隔离。

```sh
uv run python -m unittest discover -s tests -p test_medals.py
```
