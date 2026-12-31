//! The original HTML deck keeps slots 0..30 so a saved game keeps its answers.
use serde::Deserialize;
use std::sync::LazyLock;

pub const WORDS: [char; 18] = [
    '而', '何', '乎', '乃', '其', '且', '若', '所', '为', '焉', '也', '以', '因', '于', '与', '则',
    '者', '之',
];
pub const CATEGORIES: [&str; 7] = ["并列", "递进", "承接", "修饰", "转折", "目的", "疑问代词"];
const MEANINGS: [&str; 4] = ["为什么", "什么", "哪里", "哪一个"];

// Short touchscreen labels by source action ID. Keep the full gloss in the reveal.
const LABELS: [&str; 182] = [
    "并列",
    "递进",
    "承接",
    "转折",
    "假设",
    "修饰",
    "因果",
    "目的",
    "通“尔”",
    "而已·罢了",
    "问原因",
    "作宾语",
    "作定语",
    "反问",
    "表程度",
    "语气助词",
    "通“呵”",
    "何如·怎样",
    "何以·凭什么",
    "疑问",
    "反问",
    "揣度或商量",
    "感叹或祈使",
    "句中停顿",
    "形副词词尾",
    "介词·同“于”",
    "紧接",
    "出乎意料",
    "限制范围",
    "判断",
    "条件·才",
    "第二人称",
    "指示·这样",
    "并列·又",
    "第三人称领属",
    "作小主语",
    "第一或二人称",
    "远指",
    "近指",
    "其中的",
    "祈使",
    "揣测",
    "反问",
    "婉商",
    "选择",
    "假设",
    "调节音节",
    "递进",
    "让步",
    "并列",
    "转折",
    "将要",
    "暂且",
    "比喻",
    "比较",
    "第二人称",
    "近指",
    "假设",
    "选择",
    "转换话题",
    "若夫·至于",
    "形容词词尾",
    "处所",
    "所字结构",
    "所字短语作定语",
    "所以·原因",
    "所以·用来",
    "做或成为",
    "认为",
    "判断",
    "治理",
    "建立",
    "起草",
    "被动",
    "目的",
    "替或给",
    "方向",
    "时间",
    "原因",
    "疑问或反诘",
    "宾语前置",
    "兼词·于此",
    "兼词·于何",
    "代词·之",
    "疑问代词",
    "句末语气",
    "句中停顿",
    "作词尾",
    "承接",
    "判断",
    "陈述或解释",
    "肯定或感叹",
    "疑问或反诘",
    "婉商",
    "原因",
    "祈使",
    "句中停顿",
    "工具",
    "凭借",
    "处置对象",
    "时间或处所",
    "介词·原因",
    "依据",
    "前置或省略",
    "引出对象",
    "并列或递进",
    "承接",
    "目的",
    "连词·因果",
    "修饰",
    "转折",
    "连接方位",
    "时间方位范围",
    "调节音节",
    "认为",
    "任用",
    "率领",
    "名词·缘由",
    "通已·已经",
    "通已·停止",
    "以…为…被动",
    "以…为…意动",
    "凭借",
    "趁机",
    "经由",
    "原因",
    "副词·承接",
    "机缘",
    "沿袭",
    "连词·承接",
    "结果",
    "处所或时间",
    "原因",
    "对象",
    "被动",
    "比较",
    "伴随",
    "引出对象",
    "于是·因此",
    "于是·在此",
    "伴随",
    "替代",
    "比较",
    "并列",
    "给予",
    "结交",
    "对付",
    "参与",
    "赞许",
    "依据",
    "等待",
    "通“欤”",
    "顺承",
    "假设或条件",
    "转折",
    "让步",
    "选择",
    "并列",
    "判断强调",
    "已然",
    "通辄·常常",
    "条文或条数",
    "准则",
    "效法",
    "指人或事物",
    "用于数词后",
    "表样子",
    "定语后置",
    "用于时间词后",
    "句末疑问",
    "引出判断",
    "引出原因",
    "停顿",
    "第三人称",
    "指示代词",
    "承前指代",
    "定语标志",
    "取消独立性",
    "宾语前置",
    "定语后置",
    "凑足音节",
    "到…去",
];

#[derive(Debug, Clone)]
pub struct Question {
    pub text: String,
    pub target: char,
    pub position: usize,
    pub category: usize,
    pub explain: String,
    pub prompt: &'static str,
    labels: Vec<&'static str>,
    answer: usize,
}
impl Question {
    pub fn label(&self, index: usize) -> &'static str {
        self.labels[index]
    }
    pub fn key(&self) -> usize {
        self.answer
    }
    pub fn option_count(&self) -> usize {
        self.labels.len()
    }
    pub fn instruction(&self) -> String {
        if self.text == "位卑则足羞，官盛则近谀" {
            return if self.position == 2 {
                "只看前一分句，「则」连接的前后两部分是什么关系？"
            } else {
                "从两句对举看，两个「则」所在的分句是什么关系？"
            }
            .to_owned();
        }
        format!("句中「{}」的{}是？", self.target, self.prompt)
    }
    pub fn marked(&self) -> String {
        let mut sentence = String::new();
        for (i, ch) in self.text.chars().enumerate() {
            if i == self.position {
                sentence.push('【');
            }
            sentence.push(ch);
            if i == self.position {
                sentence.push('】');
            }
        }
        sentence
    }
}

fn q(text: &'static str, category: usize, explain: &'static str) -> Question {
    let target = if category == 6 { '何' } else { '而' };
    let position = text
        .chars()
        .enumerate()
        .filter_map(|(i, c)| (c == target).then_some(i))
        .last()
        .unwrap();
    Question {
        text: text.to_owned(),
        target,
        position,
        category,
        explain: explain.to_owned(),
        prompt: if target == '何' { "意思" } else { "用法" },
        labels: if target == '何' {
            MEANINGS.to_vec()
        } else {
            CATEGORIES[..6].to_vec()
        },
        answer: if target == '何' { 0 } else { category },
    }
}

#[rustfmt::skip]
fn legacy() -> Vec<Question> {
    vec![
    q("小学而大遗", 4, "小的方面要学习，大的方面却放弃了。前后意思相反。"),
    q("朝济而夕设版焉", 2, "早上渡过黄河，晚上就修筑防御工事。两件事先后发生。"),
    q("吾尝跂而望矣", 3, "我曾踮起脚来远望。“跂”写的是远望时的姿势。"),
    q("而神明自得", 2, "从而自然获得非凡的智慧。这里承接上文，表示结果。"),
    q("因人之力而敝之", 4, "依靠别人的力量，却反过来损害他。"),
    q("蟹六跪而二螯", 0, "螃蟹有六条腿和两只蟹钳。腿和蟹钳并列。"),
    q("以其求思之深而无不在也", 1, "因为他们探究、思考得深，而且无处不涉及。"),
    q("青，取之于蓝，而青于蓝", 4, "靛青从蓝草中提取，却比蓝草更蓝。"),
    q("恶得不禁恶而劝爱", 0, "怎能不禁止相互憎恨并提倡相互关爱呢？两项做法并列。"),
    q("信而见疑，忠而被谤", 4, "诚信却被怀疑，忠诚却被诽谤。两处都表转折。"),
    q("缦立远视，而望幸焉", 5, "久久站着向远处看，为的是盼望皇帝到来。"),
    q("今行而无信", 4, "现在前去却没有凭信之物。"),
    q("终继五国迁灭，何哉？", 6, "最终跟着另外五国一起灭亡，为什么呢？“何”问原因。"),
    q("君子博学而日参省乎己", 1, "君子广泛地学习，而且每天检查反省自己。"),
    q("弃甲曳兵而走", 3, "丢下盔甲，拖着兵器逃跑。“曳兵”写的是逃跑时的状态。"),
    q("吾尝终日而思矣", 3, "我曾经整天思考。“终日”修饰“思”，说明思考的时长。"),
    q("有牵牛而过堂下者", 3, "有人牵着牛从堂下走过。“牵牛”写的是经过时的状态。"),
    q("置之地，拔剑撞而破之", 2, "放在地上，拔剑一敲就把它打碎了。“破”承接“撞”。"),
    q("臣诚恐见欺于王而负赵", 2, "我实在怕被大王欺骗，因而辜负赵国。"),
    q("昔取之而有余，今守之而不足", 4, "当年攻取它尚有余力，如今守住它却力有不及。注意前后的反差。"),
    q("而耻学于师", 4, "却以向老师学习为耻。这里的“而”表示与上文相反。"),
    q("臣所以去亲戚而事君者", 2, "我离开亲人，前来侍奉您。“事君”承接“去亲戚”。"),
    q("余方心动欲还，而大声发于水上", 4, "我正心惊想回去，水面上却突然发出巨响。"),
    q("根不固而求木之长", 4, "树根不稳固，却要求树木生长。"),
    q("或异二者之为，何哉？", 6, "或许与以上两种人的表现不同，为什么呢？“何”问原因。"),
    q("而陛下说之，何也？", 4, "可是陛下却喜欢它，为什么呢？这里问的是句首的“而”。"),
    q("图穷而匕见", 2, "地图展开到尽头，匕首就露了出来。两个动作先后发生。"),
    q("余亦悔其随之而不得极夫游之乐也", 2, "我也后悔跟着他出来，因而没能尽享游览的乐趣。"),
    q("较秦之所得与战胜而得者", 3, "比较秦国得到的土地与通过战胜而得到的土地。“战胜”说明取得的方式。"),
    q("扣舷而歌之", 3, "敲着船舷唱歌。“扣舷”写的是唱歌的方式。"),
    ]
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Action {
    id: usize,
    empty_word: char,
    pos_name: String,
    action: String,
    translation: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Example {
    sentence: String,
    empty_word: char,
    target_index: usize,
    action_id: usize,
    #[serde(default)]
    ambiguous: bool,
    #[serde(default)]
    note: String,
    #[serde(default)]
    target_note: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    empty_word_actions: Vec<Action>,
    example_sentences: Vec<Example>,
}

// Do not offer near-synonyms or competing readings as mutually exclusive answers.
fn compatible(a: usize, b: usize) -> bool {
    let overlaps: &[&[usize]] = &[
        &[3, 7],
        &[11, 14],
        &[12, 19],
        &[41, 44],
        &[60, 61],
        &[64, 65],
        &[68, 72, 73],
        &[74, 81],
        &[83, 85],
        &[90, 91, 95],
        &[94, 96],
        &[98, 99, 103],
        &[100, 104, 122],
        &[102, 109, 118],
        &[105, 117],
        &[107, 108, 110, 111],
        &[112, 113],
        &[127, 130, 131],
        &[134, 138],
        &[153, 154, 158, 160],
        &[165, 168],
        &[169, 173],
        &[174, 176],
    ];
    !overlaps
        .iter()
        .any(|group| group.contains(&a) && group.contains(&b))
}

fn effect(action: &Action) -> usize {
    let label = LABELS[action.id - 1];
    if ["并列", "伴随", "选择", "并列或递进", "并列·又"].contains(&label) {
        0
    } else if ["递进", "表程度", "肯定或感叹", "判断强调"].contains(&label) {
        1
    } else if label.contains("承接")
        || ["紧接", "顺承", "因果", "结果", "到…去", "趁机"].contains(&label)
    {
        2
    } else if ["转折", "让步", "出乎意料", "被动", "比较"].contains(&label) {
        4
    } else if label.contains("目的")
        || ["对象", "处置对象", "方向", "引出对象", "祈使"].contains(&label)
    {
        5
    } else if label.contains('问') || action.pos_name.contains('疑') || label.contains("揣") {
        6
    } else {
        3
    }
}

struct Catalog {
    questions: Vec<Question>,
    active: Vec<usize>,
}
fn catalog() -> Catalog {
    let Source {
        empty_word_actions: actions,
        mut example_sentences,
    } = serde_json::from_str(include_str!("../../parse/虚词数据.json")).expect("虚词资料格式");
    let extra: Vec<Example> =
        serde_json::from_str(include_str!("../../parse/补充题目.json")).expect("补充资料格式");
    assert_eq!(actions.len(), LABELS.len());
    example_sentences.extend(extra);
    let mut questions = legacy();
    let old_len = questions.len();
    let mut active = vec![];
    let canonical = |text: &str| {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
    };
    let mut seen = std::collections::HashSet::new();
    for e in example_sentences {
        let a = &actions[e.action_id - 1];
        assert_eq!(a.id, e.action_id);
        assert_eq!(e.empty_word, a.empty_word);
        assert_eq!(e.sentence.chars().nth(e.target_index), Some(a.empty_word));
        let ordinal = e
            .sentence
            .chars()
            .take(e.target_index)
            .filter(|c| c.is_alphanumeric())
            .count();
        if !seen.insert((canonical(&e.sentence), ordinal)) {
            continue;
        }
        let mut labels = vec![LABELS[a.id - 1]];
        let mut prompt = "用法";
        let mut explain = if !e.note.is_empty() {
            e.note
        } else if e.target_note.starts_with('取') {
            e.target_note
        } else if e.sentence == "位卑则足羞，官盛则近谀" {
            if a.id == 153 {
                "只看前半句，“位卑”后接“足羞”，这里的“则”可译为“就”。".into()
            } else {
                "从全句看，“位卑”与“官盛”两种说法并列，句式相同。".into()
            }
        } else if a.translation.is_empty() || a.action == a.translation {
            format!(
                "「{}」在这里作{}，表示{}。",
                a.empty_word, a.pos_name, a.action
            )
        } else {
            format!("{} · {}，{}。", a.pos_name, a.action, a.translation)
        };
        if e.ambiguous && e.sentence == "斯亦伐根以求木茂" {
            // Both annotations agree on the part of speech.
            prompt = "词性";
            labels = vec!["连词", "介词", "动词", "名词"];
            explain =
                "「以」连接“伐根”和“求木茂”。资料列出目的和转折两种理解，两者都作连词。".into();
        } else {
            assert!(!e.ambiguous, "待核查的补充例句 {}", e.sentence);
            for b in &actions {
                if b.empty_word == a.empty_word && b.id != a.id && compatible(a.id, b.id) {
                    let alternative = LABELS[b.id - 1];
                    if !labels.contains(&alternative) {
                        labels.push(alternative)
                    }
                }
            }
        }
        assert!(labels.len() >= 4);
        active.push(questions.len());
        questions.push(Question {
            text: e.sentence,
            target: e.empty_word,
            position: e.target_index,
            category: effect(a),
            explain,
            prompt,
            labels,
            answer: 0,
        });
    }
    // Reuse the HTML-only items, but use the annotated packet for overlapping texts.
    let corpus: std::collections::HashSet<_> = questions[old_len..]
        .iter()
        .map(|q| (canonical(&q.text), q.target))
        .collect();
    for (i, q) in questions[..old_len].iter().enumerate() {
        if !corpus.contains(&(canonical(&q.text), q.target)) {
            active.push(i)
        }
    }
    Catalog { questions, active }
}
static BANK: LazyLock<Catalog> = LazyLock::new(catalog);
pub fn bank() -> &'static [Question] {
    &BANK.questions
}
pub fn pool() -> &'static [usize] {
    &BANK.active
}
