# 一字成军 · Rune 桌面版

面向希沃大屏 Windows 电脑端的本地双队竞速答题游戏。教师操作见 [使用说明](使用说明.txt)。0.3.2 内置 18 个虚词、540 个考点。原 HTML 的 30 题保留索引 0 至 29，兼容旧局及历史作答。程序运行时无须读取外部题库。

## 题库来源

- [虚词资料](../parse/虚词资料.md) 的 182 项用法下有 505 条例句标注。解析器逐行处理无译义条目、最后一条例句及同句多个考查位置。两个“斯亦伐根以求木茂”考查同一位置，改问共同词性“连词”，保留两种解释。“位卑则足羞，官盛则近谀”分别问分句内的顺承和两句之间的并列。
- [所有句子](../parse/所有句子.md) 共 382 条编号记录。忽略标点后有 360 句，其中 326 句与前表重合。[补充题目](../parse/补充题目.json) 逐项标明剩余 34 句的原编号、考点和释义，其中 3 处文字订正后与主表重复。
- 按去标点的句子及考查字位合并，得到 535 道题，再加原 HTML 独有的 5 个考点。新局遇到旧题与资料分类不一致时按《虚词资料》出题，旧局继续使用旧答案。题库顺序及选项下标用于持久化，新版题库再变更时应保留顺序或迁移存档。
- 教师台提供单字专项、混合挑战、经典对战、错题强化、全题库征战。征战快照按班级保存。个人错题按每位学生每道题的最近一次实际作答判定。

## 运行

把 `dist/一字成军-v0.3.2-Windows-x64.zip` 完整解压到 Windows 10 / 11 x64，再运行 `一字成军.exe`。应用默认全屏。参数 `--windowed` 可用窗口启动，`--cpu` 强制由 CPU 绘制。试用包的 `兼容模式.cmd` 使用这两个参数。

在「换选手」中点头像选择答题主将，点卡片下方按钮调整队员。主将之外的队员按当前答题榜排序，前三位从主将身后向外依次站位。切换「班级累计」或「本局」同步重排。未上榜的队员按昵称排在已上榜队员之后。隐藏榜单时全部按昵称排队，并隐藏后排昵称。排名仅决定位置，装备与胜负仍按答题规则结算。

点主将头像或班内玩家卡片的「装扮」打开个人装扮阁。8 款武器皮肤同时支持弓刀盾，8 套战甲与 8 套仙衣共享服装栏。8 只精灵和四神兽共享独立随行栏，可单独兑换和收回。升级 0.3.0 存档时按历史仙衣一次性补发原精灵。战斗特效读取主将的武器、衣装和随行伙伴。装扮阁调用同一渲染器预览交锋，演示不写入游戏状态。试穿独立于存档，购买确认后仅装备所选单件。兑换可用余额按本班个人累计积分减去历史消费计算，最低为 0。排行、题目得分、战力与战旗保持独立。

每只伙伴都可按「初遇 → 觉醒 → 神话」逐阶解锁。初遇保留原价，后两次进化分别花费 30 分和 60 分。每一阶有独立的外观、招式和助攻动画。所有形态可以预览，已解锁的形态可免费换回。装扮阁的形态栏与实战共用图像及招式数据。

画面使用 Windows DirectWrite 渲染文字。界面位置和边框按实际像素对齐，战场保留最近邻采样，头像和装备在合适的尺寸下按整数倍显示。长句按分句换行，考点按原句字位标记。建议使用屏幕原生分辨率。

SQLite 数据库位于 `%LOCALAPPDATA%\WordArmy\classroom.sqlite3`。同一用户只开一个存档实例。退出应用后可备份数据库。需要一次无存档演练时，可在单独的 PowerShell 进程中设置 `$env:WORD_ARMY_TEST = '1'` 再运行程序。教师台无权限分级，建议教师监督管理操作。

## 编译与检查

使用 x64 Windows、Rust stable MSVC 工具链、Visual Studio 的 C++ 生成工具、Windows SDK 和 PowerShell 7。图标及文件版本由 SDK 提供的 rc.exe 写入。Rune 固定使用 [anomalyco/rune 的 080b627](https://github.com/anomalyco/rune/tree/080b6271e3f0d3e15b2d7c0a718265217a6a8084)。首次构建需拉取 Cargo.lock 中的依赖。以下命令在本目录运行。

```powershell
# 更新或核对题库时使用 Python 3.13，无额外依赖
python3.13 -B -X utf8 ../parse/convert_to_json.py
python3.13 -B -X utf8 ../parse/check_supplement.py
python3.13 -B -X utf8 -m unittest discover -s ../parse
cargo fmt --all --check
cargo test --release --locked -- --test-threads=1
./scripts/package.ps1
```

打包脚本在单独的 target 目录生成静态链接 MSVC 运行库的 x64 EXE，并将程序、使用说明、兼容模式和第三方声明压入 ZIP。已有依赖缓存时可加 `-Offline`。依赖变更后先运行 `./scripts/notices.ps1` 更新第三方声明。

### 界面回归

```powershell
New-Item -ItemType Directory -Force qa
cargo run --release --locked --features rune/tooling -- --snap qa/ready.png --scene ready
```

用 `awaken`、`myth`、`myth-fox`、`myth-tiger`、`myth-shell`、`myth-phoenix`、`myth-flower`、`myth-assist`、`myth-spar`、`evolve`、`dragon`、`tiger`、`phoenix`、`tortoise`、`pet`、`travel`、`sparring`、`assist`、`weapons`、`armor`、`fairy`、`fox`、`star`、`jade`、`bunny`、`flower`、`mermaid`、`butterfly`、`exchange`、`costumes`、`dressed`、`squad`、`lineup`、`formation`、`rank2`、`ready`、`answer`、`forge`、`battle`、`clash`、`end`、`new`、`editor`、`players`、`rank`、`teacher`、`special`、`mixed`、`campaign`、`mistakes`、`long`、`longforge`、`longbattle`、`big`、`review`、`two`、`classes`、`help` 查看测试画面。截图和单元测试都使用独立数据，测试相机模块使用合成图，不开启设备。

运行 `node qa/battle-preview.cjs --squad` 可离线生成队员从待命到交锋的动画预览。用 `--skins` 生成兵器和战甲图鉴，用 `--fairies` 生成仙衣与精灵搭配预览，用 `--beasts` 生成四神兽图鉴及两组对决动图，用 `--evolution` 生成 36 个形态的图鉴和进化交锋动图。需要 Node、sharp 0.35+ 和 rustc。

## 实现

- `src/app.rs` 与 `src/ui.rs` 使用 Rune 的窗口、触摸、编辑框、像素纹理和计时接口。以 1600 × 900 逻辑坐标缩放。左右两套选项直接接收按下事件。最先到达的有效答案立即结算，另一侧不计分。结算后短暂保护装备和翻页等按钮，避免跟随的触摸误操作。旧存档中尚未选答的 `Answer` 恢复为两队都能选答的 `Ready`。
- `src/game.rs` 负责判分、装备、阵型和战旗。动画可跳过，撤销会按已确认作答重算本局。战力只决定战旗，答题分相同时才比较战旗。
- `src/wardrobe.rs` 管理皮肤目录、价格和试穿状态，`src/ui/shop.rs` 绘制装扮阁。SQLite 的 `outfits` 表按学生、装备栏和款式记录消费价及穿戴状态。存档版本 302 新增 `level`（最高解锁阶段）和 `form`（当前阶段），原有伙伴默认 1，`paid` 保存实际累计花费。购买、进化和装备切换均在写事务中核对并保存，每栏只允许一件已穿戴物品。
- `src/store.rs` 按班级保存对局快照和逐题记录，榜单从记录汇总。班内昵称唯一，头像用八个部件编号保存。首次升级写入队伍字段，优先使用当前主将位置，其次取最后一次上场的队伍。未能确定的玩家保持未分队。
- `src/art/` 在本机绘制原创像素人物、战场与粒子动效。交锋由两轮阵型进攻和一次中央决胜组成，总时长 2.82 秒。`impact.rs` 依据已结算的胜负绘制动作，双方在命中时短暂停住，击退与火花按时间推进。镜头位移限于战场，关闭动效或跳过不会修改结算。[PixelFX](https://github.com/patch-gg/pixelfx#acting) 为表现参考，运行时无需浏览器。
- `src/camera.rs` 在用户点选后才打开 Windows 摄像头。使用 Windows FaceDetector 定位单张正脸，再根据图像分区的亮度、位置和轮廓给出三款近似外观。照片不写入档案，不用于身份识别。推荐可手动修改，随时可以走随机入口。
