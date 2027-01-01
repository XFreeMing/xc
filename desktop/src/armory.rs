//! IDs are saved in player records. Append weapons without reordering the list.
// These milestones belong to the student. A submission earns one point,
// with one more for a correct answer. No equipment has an intrinsic tier.
pub const TIERS: [&str; 6] = ["初见", "萌芽", "磨砺", "精通", "大成", "神器"];
pub const REQUIRED: [usize; TIERS.len()] = [0, 4, 10, 20, 40, 70];

pub fn mastery(effort: usize) -> usize {
    REQUIRED.partition_point(|&threshold| threshold <= effort) - 1
}

pub const COLORS: [u32; 6] = [0xf7f3ea, 0x79e897, 0x7fcaff, 0xffad54, 0xff696f, 0xffdf68];
pub const ELEMENTS: [&str; 6] = ["火", "雷", "冰", "风", "星", "墨"];
#[path = "choreography.rs"]
mod choreography;
pub use choreography::{Choreography, Formation, Reaction, Voice, choreography};

#[path = "stories.rs"]
mod stories;
pub use stories::STORIES;

#[path = "careers.rs"]
mod careers;
#[path = "role_sets.rs"]
mod role_sets;
pub use careers::{INTERESTS, ROLES, career, group_roles};
pub(crate) use role_sets::{Cut, Set, outfit};

pub fn role_element(role: u8) -> usize {
    career(role).element
}

pub fn role_formation(role: u8) -> Formation {
    career(role).formation
}

pub const PARTNER_NAMES: [&str; 13] = [
    "不携带",
    "藤萝花灵",
    "小白狐",
    "星星",
    "翠羽雀",
    "玉兔",
    "粉耳猫",
    "小蓝鲸",
    "蝴蝶仙子",
    "青龙",
    "白虎",
    "朱雀",
    "玄武",
];
pub const PARTNER_ELEMENTS: [usize; 12] = [3, 0, 4, 3, 2, 1, 2, 5, 1, 3, 0, 5];
pub const TINT: [u32; 6] = [0xff713c, 0xba90ff, 0x68dfff, 0x63efaa, 0xffcd54, 0x77a9ef];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    pub weapon: u8,
    pub role: u8,
    /// Derived for this wielder at read time. Only weapon and role IDs are saved.
    pub tier: usize,
}

impl Loadout {
    pub const EMPTY: Self = Self::new(u8::MAX, u8::MAX);
    pub const fn new(weapon: u8, role: u8) -> Self {
        Self {
            weapon,
            role,
            tier: 0,
        }
    }
    pub fn matching_set(self) -> bool {
        (self.role as usize) < ROLES.len() && self.weapon == signature_weapon(self.role)
    }
    pub fn with_effort(self, effort: usize) -> Self {
        Self {
            tier: mastery(effort),
            ..self
        }
    }
    pub fn guest(side: usize) -> Self {
        [Self::new(0, 0), Self::new(3, 2)][side]
    }
}

/// All unordered pairs of the six affinities. The stored index is stable even
/// if a captain changes roles between questions.
#[derive(Clone, Copy)]
pub struct Combo {
    pub elements: [usize; 2],
    pub name: &'static str,
}
impl Combo {
    pub fn label(self) -> String {
        let [a, b] = self.elements;
        if a == b {
            format!("{}系共鸣", ELEMENTS[a])
        } else {
            format!("{}＋{}", ELEMENTS[a], ELEMENTS[b])
        }
    }
}
const fn pair(a: usize, b: usize, name: &'static str) -> Combo {
    Combo {
        elements: [a, b],
        name,
    }
}
#[rustfmt::skip]
pub const COMBOS: [Combo;21] = [
    pair(0,3,"烈焰龙卷"), pair(1,4,"九霄雷阵"), pair(2,5,"冰川海啸"),
    pair(3,1,"千刃风暴"), pair(4,0,"星河陨落"), pair(5,3,"万字归宗"),
    pair(0,1,"雷火双龙"), pair(2,0,"冰火两重天"), pair(5,0,"火树银花"),
    pair(1,2,"极地电网"), pair(5,1,"雷墨狂书"), pair(2,3,"暴雪飞轮"),
    pair(4,2,"彗星冰环"), pair(3,4,"纸鹤追星"), pair(4,5,"星图长卷"),
    pair(0,0,"赤龙吐息"), pair(1,1,"万钧雷霆"), pair(2,2,"冰封万里"),
    pair(3,3,"扶摇剑阵"), pair(4,4,"众星连珠"), pair(5,5,"墨染千山"),
];

pub const FAMILIES: [&str; 14] = [
    "近战", "手枪", "机枪", "狙击", "霰弹", "火箭", "激光", "弓", "弩", "法杖", "投掷", "趣味",
    "指环", "奇物",
];

/// The payload is the number of projectiles or beams, not a damage multiplier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pattern {
    Blade,
    Thrust,
    Smash,
    Shot(u8),
    Burst(u8),
    Helix(u8),
    Ricochet(u8),
    Snipe,
    Scatter(u8),
    Split(u8),
    Rocket(u8),
    Homing(u8),
    Laser(u8),
    Beam,
    Rail(u8),
    Bow(u8),
    Bolt(u8),
    FanBolt(u8),
    Magic(u8),
    Drone,
    Throw(u8),
    Disc(u8),
    Toy,
    Ring,
    Legend,
}
use Pattern::*;
impl Pattern {
    pub fn family(self) -> usize {
        match self {
            Blade | Thrust | Smash => 0,
            Shot(_) => 1,
            Burst(_) | Helix(_) | Ricochet(_) => 2,
            Snipe => 3,
            Scatter(_) | Split(_) => 4,
            Rocket(_) | Homing(_) => 5,
            Laser(_) | Beam | Rail(_) => 6,
            Bow(_) => 7,
            Bolt(_) | FanBolt(_) => 8,
            Magic(_) | Drone => 9,
            Throw(_) | Disc(_) => 10,
            Toy => 11,
            Ring => 12,
            Legend => 13,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Weapon {
    pub pattern: Pattern,
    pub name: &'static str,
    pub element: usize,
    pub color: u32,
    pub move_name: &'static str,
    pub description: &'static str,
}

const fn gear(
    element: usize,
    pattern: Pattern,
    name: &'static str,
    move_name: &'static str,
    description: &'static str,
) -> Weapon {
    let color = TINT[element];
    Weapon {
        pattern,
        name,
        element,
        color,
        move_name,
        description,
    }
}

#[rustfmt::skip]
const ORIGINAL: &[Weapon] = &[
    gear(0, Blade, "赤练刀", "弧月斩", "刀锋划出一道火红弯月。"),
    gear(1, Thrust, "银缨枪", "奔雷刺", "枪尖聚雷，长驱直入。"),
    gear(3, Blade, "青锋戟", "破阵风", "戟刃横扫，卷起青色疾风。"),
    gear(2, Blade, "寒泉剑", "霜华闪", "剑气掠过，留下冰晶。"),
    gear(0, Smash, "开山斧", "熔岩裂", "当头劈落，迸出火星。"),
    gear(4, Smash, "金轮钺", "日轮破", "大钺挥出金色半轮。"),
    gear(5, Blade, "如意钩", "回锋钩", "一笔折回，钩出墨迹。"),
    gear(2, Thrust, "分水叉", "三叠浪", "三叉齐发，寒潮破阵。"),
    gear(1, Blade, "九节鞭", "闪电链", "鞭梢抖出曲折电光。"),
    gear(4, Smash, "鎏金锏", "金光叩", "金锏横击，碎星飞溅。"),
    gear(1, Smash, "震天锤", "平地雷", "重锤落地，雷光震开。"),
    gear(3, Thrust, "飞鹰抓", "掠影爪", "鹰爪突进，疾风撕开三道痕。"),
    gear(2, Blade, "月牙镋", "冰轮卷", "弯刃扫出一轮寒光。"),
    gear(5, Thrust, "乌木棍", "点墨棍", "棍尖点过，墨花绽开。"),
    gear(4, Thrust, "破云槊", "穿星芒", "长槊直刺，星光一路相随。"),
    gear(0, Smash, "狼牙棒", "火花擂", "狼牙落下，火花四溅。"),
    gear(5, Blade, "判官拐", "折笔击", "横拐折锋，画出一记重墨。"),
    gear(3, Smash, "流星锤", "旋风坠", "链锤兜转，带着风声飞出。"),
    gear(3, Bow(1), "竹叶弓", "飞叶箭", "一箭穿风，竹叶随行。"),
    gear(5, Bolt(3), "纸鸢弩", "墨翼连发", "纸鸢化作带墨的飞矢。"),
    gear(4, Shot(2), "蜂巢弹弓", "蜂蜜弹", "弹珠带着金色碎光弹出。"),
    gear(0, Smash, "弹力拳套", "弹簧重拳", "热拳弹出，隔空敲响战鼓。"),
    gear(3, Blade, "旋风扇", "风刃开屏", "轻摇扇面，送出一阵风刃。"),
    gear(1, Magic(3), "青竹笛", "惊雷曲", "笛声唤来跳动的电弧。"),
    gear(2, Toy, "冰糖葫芦", "糖霜串串", "一串糖球，撞开碎冰花。"),
    gear(2, Burst(6), "泡泡水枪", "咕噜连射", "小泡泡成群追着对手跑。"),
    gear(1, Disc(1), "磁力飞盘", "电磁回旋", "带电的飞盘划过战场。"),
    gear(4, Magic(1), "星光法杖", "许愿流星", "杖尖闪烁，送出一颗流星。"),
    gear(1, Magic(3), "雷电鼓", "霹雳鼓点", "鼓点落下，紫电应声而至。"),
    gear(2, Thrust, "深海鱼叉", "潮汐穿刺", "鱼叉引出深海寒流。"),
    gear(0, Beam, "烈焰喷笔", "火焰涂鸦", "把一整管火焰喷向前方。"),
    gear(0, Rocket(1), "火箭大葱", "葱天一炮", "大葱点火，拖出长长的尾焰。"),
    gear(4, Blade, "日轮双刃", "双日同辉", "两道日光交错斩落。"),
    gear(1, Smash, "积木机甲拳", "拼装铁拳", "拼起雷电铁拳，一拳出击。"),
    gear(4, Magic(7), "流星雨伞", "晴天星雨", "伞面一开，星星纷纷落下。"),
    gear(3, Burst(12), "彩虹加特林", "七彩连射", "枪管转动，彩弹排成虹桥。"),
    gear(0, Blade, "40米大长刀", "一刀到天边", "再退三步也躲不开这道刀光！"),
    gear(4, Rocket(1), "超级大宝贝", "笑脸大烟花", "一颗笑脸飞出去，炸开满天烟花。"),
    gear(1, Toy, "闪电烤鱼", "外焦里电", "鱼尾一甩，电光四射。"),
    gear(5, Toy, "黑洞书包", "作业吸星术", "书包一开，连光都被卷进去。"),
    gear(3, Disc(1), "暴风陀螺", "龙卷回旋", "飞旋的陀螺掀起小型风暴。"),
    gear(0, Rocket(1), "龙牙重炮", "龙息轰鸣", "炮口蓄起炽热的龙息。"),
    gear(3, Legend, "定海神针", "乾坤一棒", "神针迎风变大，横扫战场。"),
    gear(5, Legend, "山河画卷", "江山入墨", "画卷展开，浓墨奔涌而出。"),
    gear(2, Legend, "时光沙漏", "凝时冰雨", "沙粒化作漫天冰晶。"),
    gear(1, Legend, "天外飞剑", "引雷剑阵", "飞剑携着雷电破空而来。"),
    gear(4, Legend, "星环天仪", "轨道星爆", "星环汇聚，星芒在阵前爆开。"),
    gear(5, Legend, "万象橡皮擦", "一擦清屏", "一块巨大的橡皮擦过战场。"),
    // 48–59
    gear(4, Shot(2), "啵啵手枪", "双响礼炮", "两颗软木塞一前一后，蹦出金星。"),
    gear(3, Burst(5), "豌豆连发机", "豆豆快跑", "一排小豌豆拖着嫩绿尾巴冲出去。"),
    gear(2, Snipe, "望远镜步枪", "冰点准星", "瞄准线缩成一点，一束寒光穿过靶心。"),
    gear(0, Scatter(5), "爆米花喷筒", "香脆开花", "五粒玉米扇形散开，撞到就变爆米花。"),
    gear(0, Rocket(1), "纸筒火箭", "嗖到天边", "纸火箭抛出弧线，落地绽开火星。"),
    gear(1, Laser(1), "红笔激光", "点名光线", "笔尖闪一下，一条细光线穿过全场。"),
    gear(3, Bow(1), "竹片短弓", "一叶穿林", "弓弦蓄满，一支叶箭呼啸而过。"),
    gear(5, Bolt(2), "铅笔小弩", "双线速写", "两支小铅笔拉出平行的墨线。"),
    gear(4, Magic(3), "萤火棒", "三颗愿望", "三只金色萤火虫绕个圈，一起飞向目标。"),
    gear(5, Throw(3), "纸飞机", "编队起飞", "三架小飞机组成雁阵，滑翔落下。"),
    gear(2, Toy, "篮球小子", "冰球上篮", "运球两下，弹起一个结霜的空心球。"),
    gear(0, Ring, "友情指环", "击掌火花", "队员的火光汇聚在指尖，击出火花。"),
    // 60–77
    gear(0, Shot(3), "辣椒左轮", "火辣三连", "连点三发小火苗，最后一发炸出辣椒籽。"),
    gear(2, Shot(1), "雪糕手枪", "甜筒冻冻", "冰淇淋球飞出，啪地开成一朵冰花。"),
    gear(1, Burst(7), "电池冲锋枪", "正负交替", "电极轮换，七道紫电连成一排。"),
    gear(5, Helix(4), "双管墨水枪", "双螺旋", "两股墨点一上一下，相互绕着飞行。"),
    gear(4, Ricochet(3), "跳跳糖步枪", "连环弹跳", "糖丸连续反弹，每碰一次就溅出星星。"),
    gear(3, Snipe, "竹节神射", "破风一线", "对准风眼，竹节弹带着竹叶穿行。"),
    gear(3, Scatter(7), "蒲公英霰弹", "风送种子", "七颗小种子分头出发，落地生出嫩芽。"),
    gear(4, Split(5), "蜂窝短炮", "小蜂分队", "蜂巢弹行至半空，分成五只小蜜蜂。"),
    gear(1, Rocket(2), "双响火箭", "二踢脚", "两枚火箭上下夹击，各自炸出闪电。"),
    gear(2, Laser(2), "冰镜射线", "镜面折光", "一束光撞上冰镜，折成两束寒光。"),
    gear(4, Bow(3), "满月猎弓", "月牙箭", "蓄力开弓，三支金箭组成一轮弯月。"),
    gear(1, Bolt(4), "发条连弩", "四连机括", "弓臂抖动，四道电矢依次弹出。"),
    gear(0, Magic(5), "南瓜灯杖", "灯火小队", "杖头跳出五朵小火苗，围拢再出击。"),
    gear(3, Disc(1), "西瓜回旋镖", "瓜分快乐", "半片西瓜飞出去又拐回来，沿途甩出瓜籽。"),
    gear(5, Throw(5), "飞花书签", "五页穿风", "五张彩色书签展开，拖出一串墨点。"),
    gear(2, Toy, "企鹅保龄球", "冰道全中", "圆滚滚的企鹅滑过冰道，撞飞一排球瓶。"),
    gear(5, Ring, "同桌指环", "墨迹传递", "墨光连起同桌，汇成一大滴墨水。"),
    gear(4, Drone, "纸鹤浮游炮", "课间巡航", "纸鹤从肩头起飞，盘旋着抛下两束星光。"),
    // 78–95
    gear(1, Shot(4), "线圈双枪", "电火交织", "两支手枪轮流吐出带电的圆环。"),
    gear(4, Burst(9), "星光打印机", "满分连印", "一枚接一枚的小星章，印出金色长线。"),
    gear(3, Helix(6), "青蛇双管", "蛇形穿梭", "两列风弹上下穿梭，首尾互相追赶。"),
    gear(0, Snipe, "日出狙击镜", "旭日一点", "聚焦成一个太阳，直线贯穿留下火环。"),
    gear(2, Scatter(9), "雪花霰弹枪", "冰晶散射", "九片雪花同时散开，形成一把冰扇。"),
    gear(0, Split(7), "榴莲开花器", "榴莲忘返", "榴莲飞到一半裂开，果肉像火星一样散开。"),
    gear(4, Homing(3), "星星追踪弹", "拐弯找人", "三枚星形火箭先散开，再转弯命中同一点。"),
    gear(5, Rocket(3), "乌贼火箭筒", "墨汁烟幕", "三只乌贼划出弧线，撞出墨色云团。"),
    gear(0, Beam, "阳光放大镜", "持续聚光", "镜片蓄光，持续照出一条滚烫的光柱。"),
    gear(1, Rail(1), "磁轨加速器", "极电冲波", "蓄起一个大电球，沿磁轨冲出一圈圈电波。"),
    gear(3, Bow(5), "五叶长弓", "竹影五重", "五支飞箭自扇面收拢，划出一片竹林。"),
    gear(2, FanBolt(5), "冰棱扇弩", "五棱齐射", "一次扣弦，五枚冰棱平铺成扇面。"),
    gear(5, Magic(7), "乌云画笔", "墨雨点点", "笔尖画出一朵云，落下七滴水墨。"),
    gear(1, Disc(2), "雷光手里剑", "双轮电网", "两枚电轮往返交错，拉出一道闪电网。"),
    gear(3, Throw(3), "风车标枪", "三叶旋矛", "三支旋转的风矛先后飞出，带着风车尾翼。"),
    gear(0, Toy, "烤红薯大炮", "烫手山芋", "一只烫手红薯落地，热气变成三朵蘑菇云。"),
    gear(3, Ring, "接力指环", "顺风接力", "风从队尾传向主将，掀起回旋风浪。"),
    gear(2, Drone, "飞雪小卫星", "双星降温", "肩头升起小卫星，交叉射下两束冰光。"),
    // 96–113
    gear(5, Shot(5), "乌墨五连", "水墨五笔", "墨弹一发接一发，落点溅出五瓣花。"),
    gear(0, Burst(12), "火龙卷机枪", "燃烧弹幕", "枪管预热，十二发火弹划出灼热的尾迹。"),
    gear(1, Ricochet(5), "弹簧电磁枪", "闪电跳格", "五颗电珠连环反弹，接起一条电光折线。"),
    gear(4, Snipe, "北斗瞄准仪", "星河贯穿", "七颗星排成准星，一点星芒贯穿星环。"),
    gear(5, Scatter(11), "毛笔霰弹炮", "泼墨成扇", "十一滴飞墨沿扇骨铺开，留下墨花。"),
    gear(1, Split(9), "裂变电球", "球状闪电", "一颗电球在半空裂成九条电蛇。"),
    gear(3, Homing(5), "蜻蜓导弹群", "点水追踪", "五只蜻蜓在高低空转弯，最后俯冲到一起。"),
    gear(0, Rocket(4), "烟花发射架", "四方贺彩", "四束烟花依次升起，落地炸开焰火。"),
    gear(3, Laser(3), "三棱风镜", "三色折射", "一束激光分成三道，折射出清亮风纹。"),
    gear(2, Beam, "极地光束", "零度扫射", "蓝色光柱上下扫动，沿途生出冰刺。"),
    gear(5, Rail(2), "砚台轨道炮", "浓淡双波", "两个墨团依次加速，晕开两层波纹。"),
    gear(0, Bow(3), "火羽神弓", "火鸟掠空", "蓄力放出三支火羽箭，形似展翅的火鸟。"),
    gear(4, Bolt(6), "六芒重弩", "星阵连发", "六支金光箭从六芒阵中依次射出。"),
    gear(1, Magic(8), "雷云法杖", "八方引电", "八个电球围住目标，同时落下雷光。"),
    gear(4, Disc(3), "金币飞碟", "招财三转", "三枚巨型金币旋转飞回，洒下金色碎光。"),
    gear(5, Toy, "吸墨黑板擦", "错字消失", "飞过的地方留下一条干净的白色粉笔道。"),
    gear(2, Ring, "冰川指环", "同心冰盾", "全队的寒气结成盾牌，随后飞出一排冰棱。"),
    gear(0, Drone, "喷火小火车", "呜呜开炮", "袖珍火车沿空中轨道驶过，连续喷出火弹。"),
    // 114–131
    gear(3, Shot(6), "六翼风神枪", "贴地疾风", "六发疾风贴地掠去，命中刮起旋风。"),
    gear(2, Helix(9), "冰川双螺旋", "双龙戏雪", "双股冰弹螺旋前行，尾部拖出雪花。"),
    gear(4, Ricochet(7), "弹跳金豆机", "七连跳", "七颗金豆连续反弹，铺开金色弹幕。"),
    gear(1, Snipe, "雷暴观测站", "天雷点名", "锁定准星，雷光贯穿，随后一道天雷劈落。"),
    gear(0, Scatter(13), "红莲霰弹炮", "十三瓣莲", "十三发赤焰散开，霰弹在空中开出红莲。"),
    gear(3, Split(11), "孢子大魔王", "蘑菇开会", "巨大蘑菇弹在半空裂成十一颗绿色孢子。"),
    gear(2, Homing(6), "冰鲨巡航弹", "六鲨出海", "六枚小鲨鱼导弹忽高忽低，卷着冰浪回头。"),
    gear(1, Rocket(5), "五雷轰顶", "五路落雷", "五枚雷火箭高抛落地，落点劈下闪电。"),
    gear(4, Laser(5), "万花筒镭射", "五光十色", "光束分成五道星芒，在空中多次折返。"),
    gear(5, Beam, "墨龙光炮", "毛笔写长虹", "墨色光柱横扫战场，一圈圈墨晕随之推开。"),
    gear(0, Rail(3), "熔岩轨道炮", "三重震波", "三颗熔核沿轨道加速，连续炸开三道冲击波。"),
    gear(1, Bow(7), "七弦雷弓", "雷弦共鸣", "七条雷弦齐震，电箭在半空交织成网。"),
    gear(3, FanBolt(9), "孔雀大连弩", "孔雀开屏", "九枚翠羽铺成扇面，一起射向前方。"),
    gear(2, Magic(10), "暴雪权杖", "十面冰封", "十片冰晶环绕旋转，再聚成一场暴雪。"),
    gear(0, Throw(5), "烈焰锅铲", "颠勺大师", "五把锅铲轮流翻飞，一路甩出红火星。"),
    gear(1, Ring, "并联指环", "全班来电", "电路连到每一个队友，所有电光同时汇聚。"),
    gear(5, Drone, "影子抄写员", "分身代笔", "墨色分身浮在空中，左右夹击发射墨线。"),
    gear(4, Toy, "放学铃铛", "叮铃下课", "大铃铛左右摇摆，金色声波一圈圈震开。"),
    // 132–143
    gear(1, Legend, "万雷天鼓", "天地齐鸣", "鼓面悬在高空，连续鼓点引来天雷。"),
    gear(2, Legend, "冰河巨鲸", "鲸落万里", "一尾冰鲸跃出海面，落下激起巨浪。"),
    gear(0, Legend, "太阳煎蛋锅", "荷包太阳", "把小太阳颠上天，落地煎出巨型荷包蛋。"),
    gear(3, Legend, "风神芭蕉扇", "一扇起飞", "芭蕉扇卷起巨型龙卷风，吹飞漫天树叶。"),
    gear(4, Legend, "银河弹珠机", "星球碰撞", "三颗小行星沿轨道高速绕行，汇成金色星爆。"),
    gear(5, Legend, "大文豪之笔", "落笔成山", "巨笔当空写出一个山字，墨点化作群峰。"),
    gear(4, Ring, "班级之星", "众星捧月", "全队点亮一张星图，星光汇成一轮满月。"),
    gear(1, Rail(4), "天空磁轨列车", "列车进站", "四节带电车厢沿磁轨呼啸而过。"),
    gear(2, Beam, "极光鲸鱼枪", "北极长夜", "鲸口吐出一幕极光，光带扫过整片天空。"),
    gear(0, Homing(8), "凤凰翎羽", "八羽归巢", "八羽升空盘旋，从不同角度飞向同一点。"),
    gear(3, Magic(12), "春风种子杖", "万物生长", "十二颗种子从空中落下，地上长出小树林。"),
    gear(5, Toy, "无限作业本", "千页风暴", "作业本无限翻页，整片天空下起纸张雨。"),
];

// Keep saved IDs stable. Each matching piece is real equipment, so it can
// also be tried with a different role and levelled like the original gear.
pub const FIRST_RELIC: u8 = 144;
pub const fn signature_weapon(role: u8) -> u8 {
    FIRST_RELIC + role
}
pub const WEAPONS: &[Weapon] = &{
    assert!(ORIGINAL.len() == FIRST_RELIC as usize);
    let mut items = [ORIGINAL[0]; ORIGINAL.len() + ROLES.len()];
    let mut i = 0;
    while i < ORIGINAL.len() {
        items[i] = ORIGINAL[i];
        i += 1;
    }
    let mut role = 0;
    while role < ROLES.len() {
        let spec = outfit(role as u8);
        items[ORIGINAL.len() + role] = gear(
            careers::HEROES[role].element,
            spec.pattern,
            spec.name,
            spec.motion,
            spec.description,
        );
        role += 1;
    }
    items
};

// 255 is reserved for an absent player.
const _: () = assert!(ROLES.len() <= u8::MAX as usize && WEAPONS.len() <= u8::MAX as usize);

pub fn weapon(id: u8) -> &'static Weapon {
    WEAPONS.get(id as usize).unwrap_or(&WEAPONS[0])
}

// Each participant contributes a role, a weapon and optionally one companion. Evolution
// changes the artwork, but never invalidates a combination the team already has.
pub fn affinities(gear: [Loadout; 4], companions: [u8; 4]) -> [u8; 6] {
    let mut votes = [0; 6];
    for (kit, partner) in gear.into_iter().zip(companions) {
        let Some(item) = WEAPONS.get(kit.weapon as usize) else {
            continue;
        };
        votes[item.element] += 1;
        if (kit.role as usize) < ROLES.len() {
            votes[role_element(kit.role)] += 1;
        }
        if (1..=36).contains(&partner) {
            votes[PARTNER_ELEMENTS[(partner as usize - 1) % 12]] += 1;
        }
    }
    votes
}

pub fn fusion(gear: [Loadout; 4], companions: [u8; 4]) -> usize {
    let votes = affinities(gear, companions);
    let leader = role_element(gear[0].role);
    // Pick the two most represented affinities. Break ties with the captain's
    // role, then their weapon. Only a single element yields pure resonance.
    let preferred = weapon(gear[0].weapon).element;
    let weight = |&e: &usize| (votes[e], e == leader, e == preferred, std::cmp::Reverse(e));
    let first = (0..6).max_by_key(weight).unwrap();
    let second = (0..6)
        .filter(|&e| e != first && votes[e] > 0)
        .max_by_key(weight)
        .unwrap_or(first);
    COMBOS
        .iter()
        .position(|c| c.elements == [first, second] || c.elements == [second, first])
        .expect("all affinity pairs are listed")
}

/// All Fibonacci milestones within the 540-question pool.
pub const MILESTONES: [u16; 12] = [2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377];

pub fn next_milestone(streak: usize) -> usize {
    let (mut prev, mut next) = (1usize, 2usize);
    while next <= streak && next != usize::MAX {
        (prev, next) = (next, prev.saturating_add(next));
    }
    next
}

pub fn milestone(streak: usize) -> u16 {
    if streak >= 2 && next_milestone(streak - 1) == streak {
        u16::try_from(streak).unwrap_or(0)
    } else {
        0
    }
}

pub fn strike_name(level: u16) -> &'static str {
    match level {
        2 => "协同追击",
        3 => "合体",
        5 => "终极合体",
        8 => "八方剑阵",
        13 => "天陨星河",
        21 => "凤凰展翼",
        34 => "万象归一",
        55 => "冰莲千绽",
        89 => "雷霆天门",
        144 => "羿射九日",
        233 => "双龙逆鳞",
        377.. => "六相开天",
        _ => "普攻",
    }
}

pub fn duration(level: u16) -> f64 {
    match level {
        2 => 1.25,
        3 => 1.65,
        5 => 2.1,
        8 => 2.3,
        13 => 2.5,
        21 => 2.7,
        34 => 2.9,
        55 => 3.,
        89 => 3.1,
        144 => 3.25,
        233 => 3.45,
        377.. => 3.7,
        _ => 1.2,
    }
}

/// Show the signature shape before the contact flash obscures it.
pub fn preview_phase(level: u16) -> f32 {
    match level {
        3 | 5 => 0.68,
        8 => 0.49,
        13 => 0.45,
        21 => 0.4,
        34 => 0.39,
        55 => 0.48,
        89 => 0.45,
        144 => 0.46,
        233 => 0.43,
        377.. => 0.44,
        _ => 0.43,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finishers_get_distinct_names_and_time_to_unfold() {
        let mut names = std::collections::HashSet::new();
        let mut previous = duration(0);
        for level in MILESTONES {
            assert!(names.insert(strike_name(level)));
            assert!(duration(level) > previous);
            assert!((0.0..1.0).contains(&preview_phase(level)));
            previous = duration(level);
        }
    }

    #[test]
    fn every_weapon_can_be_a_first_choice_and_an_artifact() {
        let mut names = std::collections::HashSet::new();
        for (i, w) in WEAPONS.iter().enumerate() {
            assert!(names.insert(w.name));
            let initial = Loadout::new(i as u8, 0);
            assert_eq!(initial.tier, 0);
            for (tier, points) in REQUIRED.into_iter().enumerate() {
                let equipped = initial.with_effort(points);
                assert_eq!(equipped.tier, tier);
                assert_eq!(equipped.weapon, i as u8);
                if points > 0 {
                    assert_eq!(equipped.with_effort(points - 1).tier, tier - 1);
                }
            }
            assert_eq!(initial.with_effort(usize::MAX).tier, TIERS.len() - 1);
        }
        for (i, name) in FAMILIES.iter().enumerate() {
            assert!(WEAPONS.iter().any(|w| w.pattern.family() == i), "{name}");
        }
    }
    #[test]
    fn every_role_weapon_pair_has_a_playable_finisher() {
        let ids = [0, 1, 3, 2, 5, 6];
        let mut techniques = std::collections::HashSet::new();
        for role in 0..ROLES.len() as u8 {
            for (e, &id) in ids.iter().enumerate() {
                let mut kits = [Loadout::EMPTY; 4];
                kits[0] = Loadout::new(id, role);
                let index = fusion(kits, [0; 4]);
                let combo = COMBOS[index];
                assert!(combo.elements.contains(&role_element(role)));
                assert!(combo.elements.contains(&e));
                assert_eq!(
                    combo.elements[0] == combo.elements[1],
                    role_element(role) == e
                );
                techniques.insert(combo.name);
            }
        }
        assert_eq!(techniques.len(), 21);
    }
    #[test]
    fn active_players_and_companions_combine_but_empty_slots_do_not() {
        let squad = |ids: [u8; 4]| ids.map(|id| Loadout::new(id, weapon(id).element as u8));
        for (index, (a, b)) in [(0, 2), (1, 5), (3, 6), (2, 1), (5, 0), (6, 2)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(fusion(squad([b, a, 255, 255]), [0; 4]), index);
        }
        let mut kits = squad([0, 255, 255, 255]);
        assert_eq!(fusion(kits, [0; 4]), 15);
        kits[0].role = 4;
        assert_eq!(fusion(kits, [0; 4]), 4);
        assert_eq!(fusion(squad([3, 255, 255, 255]), [0, 12, 0, 0]), 17);
        assert_eq!(fusion(squad([2, 255, 255, 255]), [12, 0, 0, 0]), 5);
        assert_eq!(fusion(squad([2, 255, 255, 255]), [36, 0, 0, 0]), 5);
    }
}
