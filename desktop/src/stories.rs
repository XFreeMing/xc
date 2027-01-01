//! Choose an action before seeing its profession. No scores or answers are stored.
pub struct Story {
    pub title: &'static str,
    pub illustration: u8,
    pub scene: &'static str,
    pub choices: [(u8, &'static str); 6],
}

pub const STORIES: &[Story] = &[
    Story {
        title: "月背来信",
        illustration: 4,
        scene: "月球背面传来六声敲击。天亮前，地球只能回复一次。你想做什么？",
        choices: [
            (4, "在星图上追踪声音的源头"),
            (32, "把六声敲击谱成一段回信"),
            (13, "改造芯片，听清最微弱的尾音"),
            (9, "算出每次停顿之间的规律"),
            (28, "试着读懂这门陌生的语言"),
            (38, "召集各国代表，商定第一句问候"),
        ],
    },
    Story {
        title: "坠落的天空城",
        illustration: 11,
        scene: "漂浮千年的城堡突然开始下沉，城下就是云海。你想接手哪项任务？",
        choices: [
            (10, "预判下一股上升气流的位置"),
            (14, "架起一座通往邻岛的悬桥"),
            (7, "驾驶飞艇穿过云层去接人"),
            (15, "转动千面镜，重启太阳引擎"),
            (40, "把有限的飞艇派到最需要的地方"),
            (11, "设计一座能在云海上漂浮的新城"),
        ],
    },
    Story {
        title: "迷路的龙鲸",
        illustration: 16,
        scene: "一头受伤的小龙鲸搁浅在港口。它的族群已经游远，你想怎么帮它？",
        choices: [
            (24, "观察它的反应，找出受伤的位置"),
            (16, "从潮声中辨认它家族的歌"),
            (39, "重画港口，留出一条洄游通道"),
            (3, "跟着伴鲸鸟寻找远去的鲸群"),
            (42, "做一款渔民愿意用的护鲸浮标"),
            (19, "让失去的海岸红树林重新长起来"),
        ],
    },
    Story {
        title: "古城最后一夜",
        illustration: 26,
        scene: "一座消失的古城重现人间，日出后又将隐去。你最想留下什么？",
        choices: [
            (5, "写下守门人没讲完的故事"),
            (27, "把祭坛的碎瓷片拼回原样"),
            (29, "拍下城中普通人的最后一夜"),
            (26, "从层层遗迹中找出建城的年份"),
            (33, "画出史书上从未出现的色彩"),
            (31, "把整座城的告别拍成一场戏"),
        ],
    },
    Story {
        title: "熔岩岛救援",
        illustration: 20,
        scene: "火山苏醒，最后一支探险队困在山脊上。你想成为救援队里的谁？",
        choices: [
            (1, "组装一台能走过熔岩的机甲"),
            (45, "沿绝壁攀上山脊，插下路标"),
            (20, "从火山的震动里读出下一次喷发"),
            (47, "用水龙驱散挡路的火墙"),
            (17, "看岩层，找出通向山外的洞口"),
            (2, "迎着灰雪带队员一个个回家"),
        ],
    },
    Story {
        title: "零重力运动会",
        illustration: 44,
        scene: "运动场忽然失去了重力，开幕式还有十分钟。你想在哪儿登场？",
        choices: [
            (36, "带全场跳一支不用落地的舞"),
            (0, "在半空读懂对手的下一次出剑"),
            (34, "把失重的球场改成闯关迷宫"),
            (43, "驾车挑战绕月赛道的第一个弯"),
            (35, "改造队服，让披风变成飞翼"),
            (44, "踢出绕过整支球队的弧线球"),
        ],
    },
    Story {
        title: "寻找消失的春天",
        illustration: 18,
        scene: "王国的日历从冬天直接跳到了夏天。要把春天找回来，你想先试哪一招？",
        choices: [
            (18, "从种子库中选出能在雪里发芽的麦子"),
            (8, "追踪一颗卡在时钟里的光粒子"),
            (46, "复刻一道只有春天才有的味道"),
            (12, "教机器从老照片里认出早春"),
            (30, "带孩子们做一堂寻找春天的课"),
            (25, "试验哪一滴药水能唤醒花苞"),
        ],
    },
    Story {
        title: "新星球的第一天",
        illustration: 6,
        scene: "沉睡百年的星舰抵达新家园。舱门将开，第一批居民需要你的哪种力量？",
        choices: [
            (6, "让星舰在陌生的地表平稳着陆"),
            (22, "听听那个不敢走出舱门的人在怕什么"),
            (41, "推算第一年粮食的供需变化"),
            (23, "陪沉睡的伙伴重新迈出第一步"),
            (37, "听取双方证据，裁决第一场争议"),
            (21, "守住休眠舱里最微弱的心跳"),
        ],
    },
];

#[cfg(test)]
#[test]
fn stories_let_every_hero_be_discovered_by_action() {
    let mut seen = std::collections::HashSet::new();
    for story in STORIES {
        for (id, action) in story.choices {
            assert!(seen.insert(id));
            assert!(!action.is_empty() && (id as usize) < super::ROLES.len());
        }
    }
    for id in 0..48 {
        assert!(seen.contains(&id));
    }
}
