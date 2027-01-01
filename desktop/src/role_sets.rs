//! The saved role ID is also the row in the outfit catalog.
//! These rows supply weapon descriptions, rendering palettes and garment cuts.
use super::{
    Pattern::{self, *},
    ROLES,
};
use Cut::*;

#[derive(Clone, Copy)]
pub(crate) enum Cut {
    Armor,
    Coat,
    Robe,
    Jacket,
    Suit,
    Skirt,
    Tunic,
    Vest,
}
#[derive(Clone, Copy)]
pub(crate) struct Set {
    pub costume: &'static str,
    pub name: &'static str,
    pub pattern: Pattern,
    pub motion: &'static str,
    pub description: &'static str,
    pub cut: Cut,
    pub colors: [u32; 5],
}
const fn set(
    costume: &'static str,
    name: &'static str,
    pattern: Pattern,
    motion: &'static str,
    description: &'static str,
    cut: Cut,
    colors: [u32; 5],
) -> Set {
    Set {
        costume,
        name,
        pattern,
        motion,
        description,
        cut,
        colors,
    }
}

pub(crate) const fn outfit(id: u8) -> Set {
    if (id as usize) < OUTFITS.len() {
        OUTFITS[id as usize]
    } else {
        OUTFITS[0]
    }
}

#[rustfmt::skip]
const OUTFITS:[Set; ROLES.len()]=[
    // 0–15
    set("烬羽战铠", "斩霞双刀", Blade, "赤锋掠影", "两柄刀一前一后，火红刀光划出弧月。", Armor,
        [0x57102a,0xc61c30,0xff6842,0xffc335,0xffed95]),
    set("霹雳动力甲", "极雷锻锤", Smash, "雷芯震地", "举起通电的重锤，借下落的冲力砸开防线。", Suit,
        [0x271c56,0x5940a0,0xa294ff,0xffb847,0x53fff9]),
    set("极峰救援服", "蓝晶冰镐", Smash, "裂冰开道", "冰镐从高处劈下，凿出一道蓝光。", Jacket,
        [0x0b2f64,0x1478b0,0x72e6ff,0xff7135,0xd6fcff]),
    set("翠羽猎装", "鹰翎长弓", Bow(3), "追风三矢", "弓弦一响，三支翎箭划出高低不同的弧线。", Tunic,
        [0x0b3e3d,0x117451,0x44db86,0xf3b44e,0xb9ff9c]),
    set("夜航星袍", "辰环星仪", Ring, "星轨环流", "星环连起队友的光点，汇成一束星光。", Robe,
        [0x231451,0x533eaa,0xb298ff,0xffc447,0xffeca3]),
    set("烟山鹤氅", "破云狼毫", Magic(4), "落墨惊风", "笔锋洒出四滴灵墨，飞旋后落在同一点。", Robe,
        [0x162443,0x39536a,0xe4f0e3,0xc02836,0x57e2dd]),
    set("白昼舱外服", "尾焰星舰炮", Rocket(2), "脉冲升空", "两枚火箭弹拖出炽热的尾焰。", Suit,
        [0x293750,0x8cabc6,0xf3f9ff,0xe64634,0x39d7ff]),
    set("极光飞行服", "翼刃飞镖", Disc(2), "双翼折返", "两枚翼刃一前一后回旋掠过战场。", Jacket,
        [0x153050,0x166581,0x64dbea,0xff7731,0xb2fffb]),
    set("离子实验袍", "对撞磁轨炮", Rail(2), "双束加速", "两束光沿磁轨加速，贯穿长空。", Coat,
        [0x2c154a,0x683997,0xe7e3ff,0xff449e,0x4ffbff]),
    set("千面法衣", "无穷棱刃", Disc(3), "分形回旋", "三片棱刃依次飞出，在空中画出相套的弧线。", Skirt,
        [0x15204d,0x38458b,0x65d5fe,0xf8994e,0xe7fcff]),
    set("惊雷雨披", "风暴云伞", Scatter(6), "霆光散射", "撑开伞面，六束电光向前散开。", Coat,
        [0x262058,0x525079,0xa5a5e1,0xffce3a,0x85ffff]),
    set("琉璃王城袍", "天工塔杖", Magic(7), "七塔星火", "杖尖的塔楼唤出七颗星火，飞旋合击。", Robe,
        [0x4a173b,0x9c3447,0xed8853,0x27c9ae,0xffdf69]),
    set("流光智械衣", "灵犀机蜂", Drone, "机群响应", "机蜂腾空锁定目标，连续发射三道光束。", Coat,
        [0x131b38,0x275881,0xadd7f8,0xff4481,0x32ffea]),
    set("金芯织甲", "蚀光刻刀", Thrust, "细线穿云", "刻刀汇光成线，向前疾刺。", Armor,
        [0x0e333f,0x0d7467,0x3bd7ae,0xffb533,0xebff8d]),
    set("悬索工装", "大桥锚弩", Bolt(3), "飞索连发", "绷紧索弦，三枚锚箭接连破空。", Vest,
        [0x252e48,0x48668a,0x8fbada,0xff8627,0xffdd6c]),
    set("日冕圣装", "聚日棱镜", Beam, "炽光贯日", "棱镜锁住阳光，放出一道持续照射的光柱。", Skirt,
        [0x682035,0xc34b15,0xffce51,0xffffd1,0x8af9fc]),
    // 16–31
    set("鲸歌潜航服","潮汐三叉戟",Thrust,"逆潮突刺","三叉戟破浪前刺，卷起一道寒潮。",Suit,[0x14274f,0x185998,0x29cae2,0xeab668,0xb4ffff]),
    set("晶窟重铠","裂晶镐",Smash,"碎岩震","晶镐凌空砸下，震开岩层。",Armor,[0x33204c,0x644797,0xd28bed,0x69e4fa,0xffecff]),
    set("麦浪田园装","金穗镰",Blade,"金风半月","金镰扫过，划出一弯明亮的麦浪。",Tunic,[0x59302b,0x9b5426,0xf6b548,0x549445,0xfff3af]),
    set("古树祭衣","森灵杖",Magic(3),"林间萤火","杖梢唤起三点灵光，先后飞向对手。",Robe,[0x112f3b,0x0b7465,0x56d390,0xcaa257,0xe0ff91]),
    set("熔山玄甲","熔岩重剑",Smash,"地火崩斩","玄岩大剑裹着地火重重劈下。",Armor,[0x1e162e,0x45334c,0x887195,0xff5127,0xffda45]),
    set("赤心白袍","心焰手术刀",Blade,"一线心焰","银刃劈出一线赤红的光。",Coat,[0x3a3455,0xb6d9e8,0xfaffff,0xeb315a,0xffafb9]),
    set("蝶梦霓裳","幻蝶月杖",Magic(5),"蝶影回环","五枚灵光从月杖飞出，画出蝶翼般的弧线。",Skirt,[0x341958,0x7c43bc,0xff9fde,0x54e5ff,0xffe6fe]),
    set("逐光动力服","逐光动力拐",Thrust,"借力逐光","蓄力踏步，挥出动力拐直击前方。",Suit,[0x183047,0x21688a,0x8de6ef,0xeeff52,0xf2ffcb]),
    set("虎纹巡护装","虎魄爪",Blade,"百兽疾爪","猛虎爪刃一闪而过，撕开风幕。",Jacket,[0x47243c,0xbc4a2b,0xffab3c,0xffe7bc,0xffec81]),
    set("星砂魔药袍","星露药瓶",Throw(3),"星露飞溅","三只装满星露的药瓶接连翻飞，划出高低不同的弧线。",Robe,[0x251744,0x552a82,0xb383eb,0x58f3cc,0xfe99dc]),
    set("青铜神卫甲","饕餮铜钺",Smash,"古钺震山","举起兽面铜钺，借古国之力劈下。",Armor,[0x122b36,0x17736f,0x75cbaa,0xd89740,0xffed9e]),
    set("青花云裳","瓷月扇",FanBolt(5),"碎瓷飞花","扇面展开，五片飞瓷向前散开。",Skirt,[0x1b295e,0x3869b3,0xb3e4fa,0xfff9e7,0xffdc73]),
    set("双声使节装","共鸣音叉",Helix(3),"双声交织","两道声浪彼此交缠，连续传向远方。",Jacket,[0x2e1d50,0x633ba6,0x958cff,0xfa5481,0x61faed]),
    set("追光战术衣","长焦相机",Snipe,"瞬间捕捉","锁定焦点，快门闪过时精准命中。",Vest,[0x161f33,0x514735,0xbc9460,0xff6634,0x6edaff]),
    set("绛纱先生袍","传薪灯杖",Magic(4),"一灯传焰","灯中飞出四簇星火，次第照亮前路。",Robe,[0x421c3d,0x94304b,0xe45342,0xffdf91,0xffb14b]),
    set("银幕燕尾服","导演喇叭",Scatter(5),"全场开机","一声开机，五道声波向四周散开。",Coat,[0x171427,0x312e51,0x7a7896,0xffdc91,0xff4d6a]),
    // 32–47
    set("夜曲燕尾礼服", "花音指挥杖", Magic(5), "五拍和弦", "指挥杖点出五拍，光弹跟着节奏跃出。", Suit, [0x29224d,0x593985,0x9370c4,0xffbc50,0xffe5a2]),
    set("泼彩画师袍", "虹彩巨笔", Blade, "长虹挥毫", "巨笔蘸满颜料，一挥便扫出长长的彩弧。", Tunic, [0x173c52,0x1b858d,0x56dbc2,0xff6676,0xffdb6d]),
    set("迷宫机动甲", "像素圣剑", Blade, "方块斩", "像素刃划破迷宫，碎光从刀尖飞散。", Armor, [0x2f206a,0x6552ba,0x9691fb,0xff4975,0x6affed]),
    set("云绡裁星裙", "裁星双剪", Thrust, "断星裁云", "双剪直刺云层，剪开一线星光。", Skirt, [0x342055,0x832a72,0xf57db9,0x52cdd1,0xffecad]),
    set("翠羽流云袖", "孔雀舞扇", FanBolt(5), "翠翎开屏", "折扇展开，五支翎箭从扇骨间飞出。", Robe, [0x0c4058,0x138773,0x80eabc,0xf5b04d,0x88eeff]),
    set("星庭裁决袍", "鎏金法槌", Smash, "一锤定音", "法槌落下，金色震波从落点向外扩散。", Robe, [0x211934,0x39304e,0x605979,0xb02942,0xffce63]),
    set("和平白羽衣", "橄榄羽笔", Magic(3), "白羽传书", "羽笔写下盟约，三束光先后飞向远方。", Coat, [0x534f89,0xb7bce2,0xfff9ee,0x23857b,0xffdf87]),
    set("霓虹街景衣", "天际量尺", Rail(2), "双轨并行", "展开量尺，两道平行光轨铺到对岸。", Jacket, [0x192447,0x235aa1,0x508fea,0xe7874b,0x63eff5]),
    set("飞驿信使装", "飞翼货舱", Drone, "云端速递", "货舱升空，从侧翼掩护主将。", Vest, [0x3c2354,0x693e9d,0xb987ff,0xff962f,0x87ffeb]),
    set("流金潮汐袍", "聚宝算盘", Burst(5), "珠落金盘", "五颗算珠连成一串，朝前方疾射。", Robe, [0x532235,0x9c3632,0xea7351,0xe9aa40,0xffe689]),
    set("焰心工坊衣", "灵感灯杖", Beam, "灵光一束", "灯丝灼亮，一束光从玻璃罩里射出。", Vest, [0x502b31,0xa04f32,0xdf8850,0x2095af,0xffdd68]),
    set("雷闪竞速服", "方格战旗", Blade, "压线超车", "黑白旗面劈开气流，沿着弯道斜切而过。", Suit, [0x222147,0x5136a3,0x9070ef,0xfb385e,0x75f3ff]),
    set("七号追风衣", "绿茵风球", Ricochet(3), "三折破门", "足球弹向空当，连续变向直奔球门。", Tunic, [0x09555b,0x149a70,0x7ce391,0xffce47,0xc8ffdf]),
    set("雪脊攀行服", "攀云飞钩", Thrust, "飞钩探壁", "钩爪向前探出，在峭壁上找到新的支点。", Jacket, [0x233957,0x286aab,0x62c4ee,0xff662c,0xffdb64]),
    set("御火主厨服", "烈焰炒锅", Smash, "翻锅震地", "铁锅翻转拍下，火星从锅底迸开。", Coat, [0x444463,0x9dade0,0xfffcf0,0xc62a39,0xffb644]),
    set("破浪救援服", "破浪水炮", Beam, "激流开路", "握稳高压水炮，水束穿过面前的火幕。", Armor, [0x28293f,0xab3419,0xf36923,0xedee64,0x82e9ff]),
];
