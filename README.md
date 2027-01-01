# 虚词大战

一个基于 Streamlit + SQLite 的虚词教学管理系统，帮助教师管理虚词用法、例句，生成试卷并导出为 Word 文档。

双队答题游戏[一字成军 · 桌面版](desktop/README.md)支持 Windows 和 macOS。Mac 用户可以直接打开解压后的「一字成军.app」，或[从源码运行和打包](desktop/README.md#macos)。[课堂使用说明](desktop/使用说明.txt) 包含建班、选手入队、拍照和兼容模式的操作步骤。

[一字成军 · 微信单人练习](practice/README.md)支持混合练习、单字专项和错题重练。用微信开发者工具导入 [wechat](wechat) 可本机试玩。开启课堂同步后，教师从「换选手 → 微信」为学生生成一次性绑定码，两端共用成长、勋章、武器、皮肤与伙伴。

## 功能特性

- **虚词用法管理**：CRUD 操作管理虚词用法（EmptyWordAction）
- **例句管理**：支持单个和批量添加例句，自动识别句子中的虚词
- **试卷生成**：根据条件筛选生成试卷，自定义题目数量
- **Word 导出**：导出试卷到 Word 文档，可控制显示选项、答案和高亮

## 快速开始

### 启动一字成军

安装 uv、Rust 和[桌面版编译工具](desktop/README.md#编译与检查)后，在仓库根目录运行 `uv run dev`，以窗口模式打开游戏。同一台电脑、同一系统账户下，这个命令和桌面版共用班级、学生、积分、装备和答题进度。请先关闭已打开的游戏窗口，再换另一种方式启动。

可点「新玩家」建档入队，也可直接共用一个键盘答题。红队按 **Q W E R**，蓝队按 **U I O P**，均依次对应 **A B C D**。只有建档后以该学生身份作答，积分才会计入个人装扮余额。

**两队各选一次，都选完才判题。** 只有一队答对时，该队获胜。两队都答对才比用时，用时短的一队获胜，用时相同则平局。两队都答错也算平局。看完解析按空格继续。

想用空白班级从第 1 题开始试用，运行 `uv run dev --preview`。设置环境变量 `WORD_ARMY_TEST=1` 或使用下方的 `--scene` 示例也会开启临时课堂。关闭窗口后试用进度即丢弃，正式课堂档案不受影响。

可用 `uv run dev --scene story` 体验故事选角，或用 `uv run dev --scene careers` 直接浏览[职业角色与专属技](desktop/README.md#角色图鉴与故事选角)。`uv run dev --scene armory` 进入武器库，`uv run dev --scene trial` 进入试招场，`uv run dev --scene ready` 预览已组队的对战。

### 启动教学管理系统

在 macOS 或 Linux 上安装 [uv](https://docs.astral.sh/uv/) 后，从项目根目录运行以下命令。脚本按 `uv.lock` 准备 Python 3.13 或更高版本和依赖，初始化数据库后在后台启动服务。

```bash
./run.sh
```

用浏览器打开 [http://localhost:7863](http://localhost:7863)。终端会显示进程号，启动日志保存在 `streamlit.log`。若已有 Python 3.13 或更高版本，也可以手动准备虚拟环境并在前台启动。

```bash
python3 -m venv .venv
.venv/bin/python -m pip install 'streamlit>=1.50.0' 'python-docx>=1.2.0'
.venv/bin/python database.py
.venv/bin/python -m streamlit run app.py --server.port 7863
```

## 使用说明

### 1. 数据管理

- 查看所有虚词用法
- 筛选特定虚词
- 添加、编辑、删除虚词用法

### 2. 例句管理

- **例句列表**：查看所有例句，支持筛选
- **批量添加**：输入多行例句，系统自动识别虚词并绑定用法
- **手动添加**：为单句选择虚词和用法

### 3. 试卷生成

- 选择虚词和词性筛选条件
- 设置题目数量
- 输入试卷标题
- 生成试卷

### 4. 试卷列表

- 查看所有试卷
- 查看试卷详情
- 导出 Word 文档
  - 控制显示选项（默认隐藏）
  - 控制显示答案（默认隐藏）
  - 控制高亮虚词（默认不高亮）

## 数据结构设计

```python

# 词性
enum class PartOfSpeech:
    VERB = "动词"
    NOUN = "名词"
    ADJECTIVE = "形容词"
    ADVERB = "副词"
    PREPOSITION = "介词"
    CONJUNCTION = "连词"
    PRONOUN = "代词"
    ARTICLE = "冠词"
    PREPOSITION = "介词"
    CONJUNCTION = "连词"
    PRONOUN = "代词"
# 虚词
enum class EmptyWord:
    而 = 1
    何 = 2
    乎 = 3
    乃 = 4
    其 = 5
    且 = 6
    若 = 7
    所 = 8
    为 = 9
    焉 = 10
    也 = 11
    以 = 12
    因 = 13
    于 = 14
    与 = 15
    则 = 16
    者 = 17
    之 = 18

# 底层数据基础管理
# 虚词作用
class EmptyWordAction:
    id: int
    emptyWord: EmptyWord
    partOfSpeech: PartOfSpeech
    action: str
    translation: str

class Sentence:
    id:str
    no:list[int]
    tags: list[str]


# 例句
class ExampleSentence:
    sentence_id: str # 例句ID
    emptyWord: List[EmptyWordAction] # 虚词作用

# 题目
class Question:
    id: int
    emptyWordAction: EmptyWordAction
    exampleSentence: ExampleSentence
    options: list[EmptyWordAction]

# 卷子
class Paper:
    id: int
    title: str
    question_count: int
    questions: list[Question]
    create_time: datetime



# 交互类

class Student:
    id: str # 手机号
    nick_name: str # 昵称
    avatar: str # 头像
    gender: int # 性别



# 答题记录
class Answer:
    id: int
    student: int
    question: int
    answer: EmptyWordAction
    answer_time: int
    is_correct: bool
    create_time: datetime



```
