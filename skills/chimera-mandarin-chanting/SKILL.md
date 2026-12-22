---
name: chimera-mandarin-chanting
description: Use CHIMERA's Mandarin phonetics and voice engine for official Mandarin Sing with Hanzi or tone-marked Pinyin, and for the project's separate experimental Mandarin Chant workflow. Keep official singing behavior distinct from custom F0-based chanting.
---

# CHIMERA 中文 Sing 与自定义吟诵工作流

## 工作流选择与能力边界

本 Skill 包含两条独立路线，共享 CHIMERA 的普通话音节、拼音和发音知识，但不能混为同一种功能。

| 路线 | 功能来源 | 输入 | 音高表达 |
|---|---|---|---|
| 官方 Mandarin Sing | CHIMERA 官方语言前端与演唱引擎 | 汉字或带声调拼音 | 歌声跟随 MIDI 旋律 |
| 自定义 Mandarin Chant | 本项目独立编写的实验性 CLI example | 中文文本，经词典转为音节 | 自定义 F0 手势表达声调轮廓 |

选择原则：

- 要把中文歌词配合 MIDI 旋律演唱，优先使用官方 Mandarin Sing。
- 要制作类似《关雎》的慢速、具有普通话声调起伏和诗词停顿的吟诵，使用自定义 Mandarin Chant。
- 不要因为两条路线共享普通话词典和音素转换代码，就认为它们具有相同的音高规划能力。
- 官方 Mandarin Speak 目前尚不支持普通话。不要把 Mandarin Sing 或自定义 Chant 描述为官方中文 Speak。

### 共享的普通话底层知识

- 汉字路线使用 `MandarinLexicon`，从 `public/data/mandarin.txt.gz` 读取字和词组读音。
- 词典优先采用最长词组匹配，再回退到单字常见读音；这不是完整的上下文 NLP 或通用中文分词系统。
- 词典实现了部分普通话变调规则，包括“不”“一”和连续三声变调。
- 拼音路线通过 `pinyin_syllable()` 将带声调拼音转换为音素段。
- 词典读音、拼音转音素和声调变调属于发音前端能力；它们本身不代表引擎已经实现普通话语音朗读的声调曲线。


## 自定义 Mandarin Chant：目标与声音风格

### 来源与实践基线：《诗经·周南·关雎》

本工作流来自本项目制作《诗经·周南·关雎》后的实验与总结。它是在 CHIMERA 现有普通话发音和声音引擎基础上，额外设计的中文吟诵流程。

关雎实践沉淀的核心内容包括：
- 按诗句和语义组织文本，设计句间与章间停顿。
- 为普通话声调设计自定义 F0 手势。
- 逐音节规划发音与音高，并通过 WAV 渲染和试听反复验证。
- 将有效的参数、发音检查和试听经验整理为可复用流程。

这条路线属于项目自定义 Mandarin Chant，不是 CHIMERA 官方 Mandarin Speak，也不能据此宣称官方 Speak 已具备普通话声调朗读能力。

将中文诗词渲染为有音高起伏的现代普通话吟唱。当前验证风格：

- 男声模型，基频约 110 Hz
- 语速较慢、从容，`rate: Some(0.5)`
- 声调由自定义 F0 手势表现，不依赖当前 speech planner 自动生成普通话声调
- 整体温润、沉静、含蓄，有吟唱感；不是严格模拟日常普通话朗诵，也不是传统戏曲唱腔
- 以《诗经·周南·关雎》全诗为基准，当前版本约 48.94 秒

## 项目环境

- 仓库：`D:\AI_projects\chimera-vocal-synth-main`
- 独立示例：`crates\chimera-cli\examples\guanju_reading.rs`
- 普通话词典：`public\data\mandarin.txt.gz`
- WAV 输出目录示例：`D:\Desktop\chimera_midi\诗经\`

只在用户明确授权时修改其他核心源码。优先将实现放在独立的 CLI example 中。不要覆盖原始音频或既有测试文件；每次使用新的输出文件名。

## 官方 Mandarin Sing 工作流

官方 Mandarin Sing 是 CHIMERA 已有的中文演唱路线，不是本项目《关雎》自定义吟诵程序。

### 来源与实践基线：Vibes《月亮代表我的心》

本工作流来自制作 Vibes 展示曲《月亮代表我的心》的实际实践，是对 CHIMERA 官方 Mandarin Sing 使用经验的整理与沉淀。

实践重点包括：
- 使用官方中文语言前端处理汉字歌词与普通话音节。
- 检查歌词音节与 MIDI 音符的对应关系。
- 验证中文发音、旋律跟随、音节时序及完整歌曲渲染。
- 后续制作其他中文歌曲时，优先复用这条官方 Sing 路线，并将新的验证经验补充到本节。

Vibes 是官方 Mandarin Sing 的项目实践来源，不是自定义 F0 吟诵流程，也不代表官方 Mandarin Speak 已支持普通话。

### 输入方式

**汉字输入（Mandarin 前端）**

- 输入普通汉字歌词。
- `MandarinLexicon` 根据字词词典读取拼音，优先匹配较长词组。
- 词典支持的变调规则会在发音转换阶段处理。
- 汉字会转换成演唱音节，再与 MIDI 旋律中的音符对应。

**带声调拼音输入（Pinyin 前端）**

- 可使用带声调符号的拼音，例如 `nǐ hǎo`、`xièxie`。
- 也可使用数字声调，例如 `ni3 hao3`。
- 拼音前端不依赖汉字词典；无声调的普通 Latin 文本通常会被路由到英语前端，而不是自动猜测为拼音。
- 拼音输入应保留明确的声调信息，避免把普通英文文本误当成中文拼音。

### 声调与旋律的关系

- 官方 Mandarin Sing 会读取声调，并在发音处理阶段应用相应的变调和轻声处理。
- 实际歌声音高跟随 MIDI 旋律；普通话声调不会自动绘制成独立的朗读式 F0 曲线。
- 不要为了让每个字呈现朗读声调，就默认改写官方 Sing 的音高规划。
- 若目标是让声调轮廓主动影响 F0，应切换到本 Skill 的自定义 Mandarin Chant 路线，并明确这是额外设计。

### 官方 Sing 的验证原则

1. 先确认输入是汉字歌词还是带声调拼音。
2. 检查多音字、词组读音和变调是否符合预期。
3. 确认歌词音节与 MIDI 音符的对应关系；延长音或 melisma 不应误判为额外汉字。
4. 先用短歌词和短 MIDI 片段验证发音、节奏及音符对应。
5. 再试听完整演唱，分别检查发音准确度、旋律跟随和音节时序。
6. 不要用自定义 Chant 的 F0 手势参数去解释或修改官方 Sing 的默认行为。


- 仓库：`D:\AI_projects\chimera-vocal-synth-main`
- 独立示例：`crates\chimera-cli\examples\guanju_reading.rs`
- 普通话词典：`public\data\mandarin.txt.gz`
- WAV 输出目录示例：`D:\Desktop\chimera_midi\诗经\`

只在用户明确授权时修改其他核心源码。优先将实现放在独立的 CLI example 中。不要覆盖原始音频或既有测试文件；每次使用新的输出文件名。

## 自定义 Mandarin Chant：核心技术流程

1. `chimera::init()` 初始化引擎。
2. 读取并解压 `public/data/mandarin.txt.gz`，加载 `MandarinLexicon`。
3. 按语义短句分组输入文本。对每个完整短句调用 `lexicon.read(phrase)`，不要先把整段拆成孤立单字查音，以便保留词组读音和词典支持的变调处理。
4. 将每个汉字及对应数字声调拼音传给 `pinyin_syllable(py, spelling)`，获得 onset、nucleus、coda 音素段。
5. 对每个音节调用 `plan_utterance()`，使用稳定的男声基准参数。
6. 保留 planner 的非 F0 手势；过滤 planner 中的 F0 手势，再叠加自定义普通话声调 F0 手势。
7. 按标点和诗句结构累加停顿时间。
8. 用 `HumanVoice` 调度全部手势并渲染 48 kHz 单声道音频。
9. 将浮点样本转换为 PCM 16-bit WAV。

## 已验证的基准参数

```rust
const FS: f64 = 48_000.0;
const BASE_F0: f64 = 110.0;

PlanOptions {
    body: BodyMix::MALE,
    t0,
    f0: Some(BASE_F0),
    rate: Some(0.5),
    intonation: Some(Intonation::Flat),
    accent: Some(0.0),
    ..Default::default()
}
```

`rate` 是语速倍率，数值越大越快。`0.5` 是《关雎》测试中用户认可的速度起点，不保证适合所有文本；改动时先渲染短句试听。

`Intonation::Flat` 用于减少 planner 自动添加的句末语调；`accent: Some(0.0)` 用于压低 planner 的重音音高起伏。自定义声调手势负责主要音高轮廓。

## 自定义声调轮廓

基准实现使用半音偏移：

```rust
fn pitch_hz(semitones: f64) -> f64 {
    BASE_F0 * 2.0_f64.powf(semitones / 12.0)
}
```

使用 `Gesture::new()` 创建 F0 控制手势：

- ramp-in：`0.015`
- ramp-out：`0.035`
- strength：声调手势通常为 `30.0`
- 标签：`"mandarin-tone"`

《关雎》当前测试版使用的近似轮廓（相对 110 Hz）：

| 声调 | 音高轮廓 |
|---|---|
| 一声 | 全段约 +1.5 半音，保持平稳 |
| 二声 | 前段约 -1.5，后段约 +2.0 半音 |
| 三声 | 前段约 -3.0，后段约 +0.5 半音 |
| 四声 | 前段约 +2.0，后段约 -2.5 半音 |
| 轻声/未知 | 约 -0.3 半音，较弱 strength（10.0） |

当前实现将音节元音区间作为声调作用范围，并在约 55% 位置分成前后两段。该轮廓是吟唱化的审美设计，不是严格的语音学声调复现。用户试听认为它更像吟唱而非朗诵，但“别有一番韵味”，因此复用时应先保留，再根据试听微调，不能擅自把它改成夸张的歌唱旋律。

planner 的 F0 手势需过滤，避免与自定义声调手势重叠：

```rust
plan.gestures
    .into_iter()
    .filter(|g| g.targets.get(ControlKey::F0).is_none())
```

非 F0 手势仍需保留，以维持发声、构音和音节时序。

## 文本分句与停顿

输入应按自然语义和标点拆成短句。每个短句附带其后停顿秒数。已验证《关雎》的起始值：

| 位置 | 停顿 |
|---|---:|
| 句内逗号 | 0.16 秒 |
| 诗句句末 | 0.48 秒 |
| 章末 | 0.78 秒 |

示例结构：

```rust
let phrases = [
    ("关关雎鸠", 0.16), ("在河之洲", 0.48),
    ("窈窕淑女", 0.16), ("君子好逑", 0.78),
];
```

循环处理每个 `(phrase, pause)`，短句完成后执行 `t0 += pause`。这组停顿适合作为《关雎》的初始值，不应视为所有诗词的固定规则。根据句法、情绪和试听结果调整。

## 发音与多音字检查

- 使用 `MandarinLexicon::read(phrase)` 获取数字声调拼音。
- 特别检查多音字、古典语境词和容易误读的字。
- 《关雎》已确认的关键读音包括：`好` 读 hǎo，`乐` 在“钟鼓乐之”中读 yuè，`参差` 读 cēn cī，`窈窕` 读 yǎo tiǎo，`芼` 读 mào。
- 现代普通话读音为基准；不要擅自加入未经依据的上古音。
- 词典读音只是初稿。生成短句后必须实际试听，必要时针对词组或单字核查。

## 编译、渲染与试听

在仓库根目录执行。每次只进行一个步骤，并先查看输出再继续。

编译检查：

```powershell
cargo check --release -p chimera-cli --example guanju_reading
```

渲染：

```powershell
cargo run --release -p chimera-cli --example guanju_reading -- "D:\Desktop\chimera_midi\诗经\输出文件名.wav"
```

试听顺序：

1. 先用一至两句短文本测试发音、速度、声调和连贯性。
2. 短句通过后再扩展全文。
3. 完整试听后再调整，不根据编译成功或 WAV 时长推断声音质量。
4. 每次调整只改变少量变量，并使用新文件名保留对照版本。

建议检查：声调自然度、字间连贯性、句末收束、章间呼吸、整体情绪，以及是否出现断字或突兀音高跳变。

## 重要边界与故障排查

- 当前流程是通过逐字音节规划与自定义 F0 手势实现的实验性中文吟唱流程；不要描述为 CHIMERA 已经内置完整的普通话朗诵声调系统。
- 每字单独调用 planner 可能造成音节边界偏碎。若听起来像逐字拼接，先检查短句时序和 planner 产生的非 F0 手势，再考虑更大粒度的规划；不要未经测试就重写整个流程。
- `GestureScore` 对重叠手势可能进行加权混合，因此避免无意的 F0 手势重叠。
- `t0`、`plan.end` 和 `plan.segments` 的时间关系必须与当前仓库 API 一致；修改时间组织后先编译并渲染短句验证。
- WAV 输出是 48 kHz、单声道、16-bit PCM。若修改采样率，需同步检查 `HumanVoice` 初始化、WAV header 和样本数。
- 不覆盖原始输入文件、之前的测试 WAV 或用户已有作品。
- 未经用户明确许可，不修改 CHIMERA 核心引擎或其他源文件。

## 复用时的推荐顺序

1. 确认目标文本、语言和吟唱风格。
2. 核查词典读音及多音字。
3. 复制独立 example 或在用户授权的文件中更新短句列表。
4. 先做短句测试，用户确认速度与声调方向。
5. 设置全文分句和停顿。
6. `cargo check`。
7. 以新文件名渲染全文。
8. 用户试听确认后，才把该版本视为完成基线。
