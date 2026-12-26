//! 英語の直訳表現。yomiyasu 3.6.1 の `calque`（型1〜型5）の検査

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::prose::Document;
use crate::rules::builtin::Builtin;
use crate::rules::{Report, RuleId};

use super::metaphor::{
    KIKU_CONTEXT_ALL, KIKU_CONTEXT_NEAR, KIKU_LITERAL_NEAR_STR, KIKU_LITERAL_SOFTWARE_STR,
    KIKU_LITERAL_SUBJECT, KIKU_TIMING, PUBLICATION_WORDS_STR, is_alnum, is_hiragana, is_kanji,
    is_katakana,
};
use super::{Visible, finding, lines, masked_words, prose_in};

pub(super) fn report(src: &str, document: &Document, builtin: &Builtin) -> Vec<Report> {
    let mut reports = Vec::new();
    if !builtin.yomiyasu_calque {
        return reports;
    }

    let doc_tech = is_doc_tech(src);
    let blocks = document
        .paragraphs
        .iter()
        .chain(&document.headings)
        .filter(|block| !block.blockquote)
        .map(|block| &block.range);
    let cells = document.table_cells.iter().filter(|cell| {
        prose_in(document, cell)
            .first()
            .is_some_and(|part| !part.context.blockquote)
    });

    for block in blocks.chain(cells) {
        for line in lines(src, block) {
            let visible = Visible::new(src, &line, document);
            let masked = masked_words(visible.unlinked());
            if masked.trim().is_empty() {
                continue;
            }
            for sent_match in V220_SENTENCE.find_iter(&masked) {
                let s = sent_match.as_str().trim();
                if s.is_empty() {
                    continue;
                }
                let sent_offset = sent_match.start()
                    + (sent_match.as_str().len() - sent_match.as_str().trim_start().len());
                let mut hits: Vec<(usize, usize, String)> = Vec::new();
                collect_type1(s, &mut hits);
                collect_type2(s, doc_tech, &mut hits);
                collect_type3(s, doc_tech, &mut hits);
                collect_type4(s, &mut hits);
                collect_type5(s, &mut hits);
                hits.sort_by_key(|(start, _, _)| *start);
                let mut seen_start = HashSet::new();
                for (start, end, word) in hits {
                    if !seen_start.insert((start, end)) {
                        continue;
                    }
                    reports.push(finding(
                        visible.source(&masked, (sent_offset + start)..(sent_offset + end)),
                        RuleId::YomiyasuCalque,
                        format!("英語の直訳表現「{word}」を使っている"),
                    ));
                }
            }
        }
    }
    reports
}

fn is_doc_tech(text: &str) -> bool {
    let mut kinds = HashSet::new();
    for m in CALQUE_TECH.find_iter(text) {
        let w = &text[m.range()];
        if !CALQUE_DOC_TECH_GENERAL.contains(w) {
            kinds.insert(w);
            if kinds.len() >= 5 {
                return true;
            }
        }
    }
    false
}

fn is_noun_start(text: &str, byte_pos: usize) -> bool {
    text.get(byte_pos..)
        .and_then(|s| s.chars().next())
        .is_some_and(|c| is_kanji(c) || is_katakana(c) || c.is_ascii_alphabetic())
}

fn is_noun_or_alnum_before(text: &str, byte_pos: usize) -> bool {
    text.get(..byte_pos)
        .and_then(|s| s.chars().next_back())
        .is_some_and(|c| is_kanji(c) || is_katakana(c) || is_alnum(c))
}

fn prev_char(text: &str, byte_pos: usize) -> Option<char> {
    text.get(..byte_pos).and_then(|s| s.chars().next_back())
}

fn calque_subject_end(sentence: &str, limit: usize) -> Option<usize> {
    let prefix = &sentence[..limit];
    let mut last: Option<usize> = None;
    for subj in CALQUE_SUBJECT_WORD.find_iter(prefix) {
        let end = subj.end();
        let rest = &prefix[end..];
        let mut ext_offsets = vec![0usize];
        for (idx, c) in rest.char_indices() {
            if ext_offsets.len() > 7 {
                break;
            }
            if is_kanji(c) || is_katakana(c) || c.is_ascii_alphanumeric() {
                ext_offsets.push(idx + c.len_utf8());
            } else {
                break;
            }
        }
        for ext_bytes in ext_offsets {
            let pos = end + ext_bytes;
            if pos >= limit {
                break;
            }
            if let Some(particle) = ["こそ", "は", "が", "も"]
                .iter()
                .find(|&&p| prefix[pos..].starts_with(p))
            {
                let p_end = pos + particle.len();
                if p_end <= limit && CALQUE_PERSON_EXT.find(&prefix[end..pos]).is_none() {
                    last = Some(p_end);
                }
                break;
            }
        }
    }
    last
}

/// 型1: 機械・システムが主語の文で人や物の動作の動詞を使う
fn collect_type1(sentence: &str, out: &mut Vec<(usize, usize, String)>) {
    if !CALQUE_VERBS
        .iter()
        .any(|&(stem, _, _)| sentence.contains(stem))
    {
        return;
    }
    if CALQUE_SUBJECT_WORD.find(sentence).is_none() {
        return;
    }
    let mut matches: Vec<(usize, usize, usize)> = Vec::new();
    for (idx, &(stem, _, ref re)) in CALQUE_VERBS.iter().enumerate() {
        if !sentence.contains(stem) {
            continue;
        }
        for hit in re.find_iter(sentence) {
            matches.push((hit.start(), hit.end(), idx));
        }
    }
    if matches.is_empty() {
        return;
    }
    matches.sort_by_key(|&(start, _, idx)| (start, idx));

    let established: Vec<std::ops::Range<usize>> = CALQUE_ESTABLISHED_TYPE1
        .find_iter(sentence)
        .map(|m| m.range())
        .collect();
    let mut covered = 0usize;
    for (start, end, idx) in matches {
        if start < covered {
            continue;
        }
        let (_, name, _) = &CALQUE_VERBS[idx];
        let matched = &sentence[start..end];
        if prev_char(sentence, start).is_some_and(is_kanji)
            && !CALQUE_COMPOUND_OK.contains(name)
            && !matched.starts_with("食べ")
        {
            continue;
        }
        covered = end;
        let Some(subject_end) = calque_subject_end(sentence, start) else {
            continue;
        };
        let gap = &sentence[subject_end..start];
        if gap.chars().count() > 30 || CALQUE_SUBJECT_BREAK.is_match(gap) {
            continue;
        }
        if CALQUE_PERSON_SUBJECT.find(gap).is_some() {
            continue;
        }
        if established
            .iter()
            .any(|r| r.start <= start && start < r.end)
        {
            continue;
        }
        let kana = CALQUE_KANA_RUN
            .find(&sentence[end..])
            .map_or("", |m| m.as_str());
        let combined = format!("{matched}{kana}");
        if CALQUE_ATTRIBUTIVE_END.iter().any(|e| combined.ends_with(e))
            && is_noun_start(sentence, end + kana.len())
        {
            continue;
        }
        if CALQUE_REQUEST.iter().any(|r| kana.starts_with(r)) {
            continue;
        }
        out.push((start, end, (*name).to_string()));
    }
}

/// 型2: 実物の名前の代わりに場所のたとえを使う名詞
fn collect_type2(sentence: &str, doc_tech: bool, out: &mut Vec<(usize, usize, String)>) {
    if !CALQUE_PLACE_HEAD.is_match(sentence) {
        return;
    }
    let mut tech: Option<bool> = None;
    let mut subject_end: Option<Option<usize>> = None;

    for hit in CALQUE_PLACE_ALWAYS.find_iter(sentence) {
        let word = &sentence[hit.range()];
        if word != "受け口" && is_noun_start(sentence, hit.end()) {
            continue;
        }
        if !word.ends_with("受け口") && !word.ends_with("の口") {
            let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
            if !is_tech {
                continue;
            }
        }
        let label = if word == "受け口" {
            "受け口"
        } else {
            "口"
        };
        out.push((hit.start(), hit.end(), label.to_string()));
    }

    for (start, end) in calque_saki_spans(sentence) {
        let word = &sentence[start..end];
        let before_start = sentence[..start]
            .char_indices()
            .rev()
            .nth(7)
            .map_or(0, |(i, _)| i);
        let before = &sentence[before_start..end];
        if CALQUE_SAKI_TIME.is_match(word)
            || CALQUE_ESTABLISHED_SAKI
                .iter()
                .any(|item| before.ends_with(item))
        {
            continue;
        }
        if !CALQUE_SAKI_KANJI
            .iter()
            .any(|k| word.ends_with(&format!("{k}先")))
        {
            let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
            if !is_tech {
                continue;
            }
        }
        out.push((start, end, word.to_string()));
    }

    for hit in CALQUE_PLACE_CONTEXT.find_iter(sentence) {
        let mut word = &sentence[hit.range()];
        if word != "の口" && is_noun_start(sentence, hit.end()) {
            continue;
        }
        let before_start = sentence[..hit.start()]
            .char_indices()
            .rev()
            .nth(9)
            .map_or(0, |(i, _)| i);
        let before = &sentence[before_start..hit.start()];
        if word == "の口" {
            let m_start = sentence[..hit.start()]
                .char_indices()
                .rev()
                .nth(5)
                .map_or(0, |(i, _)| i);
            let mouth_slice = &sentence[m_start..hit.end()];
            if CALQUE_MOUTH_REAL.is_match(mouth_slice)
                || CALQUE_MOUTH_IDIOM
                    .find(&sentence[hit.start() + 'の'.len_utf8()..])
                    .is_some_and(|m| m.start() == 0)
            {
                continue;
            }
            if before.ends_with("向け") || before.ends_with("用") {
                continue;
            }
            word = "口";
        } else if CALQUE_PLACE_REAL.is_match(before) {
            continue;
        }
        if word == "窓口" {
            if CALQUE_PLACE_ORG.is_match(before)
                || CALQUE_CODE.find(sentence).is_none()
                || has_org(sentence)
            {
                continue;
            }
        } else {
            let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
            let doc_flow = doc_tech
                && matches!(word, "入口" | "入り口" | "出口")
                && CALQUE_ENTRY_FLOW
                    .find(&sentence[hit.end()..])
                    .is_some_and(|m| m.start() == 0)
                && (*subject_end
                    .get_or_insert_with(|| CALQUE_ENTRY_SUBJECT.find(sentence).map(|m| m.end())))
                .is_some_and(|se| se <= hit.start())
                && !CALQUE_PLACE_REAL_DOC.is_match(before)
                && !CALQUE_ENTRY_WAIT
                    .find(&sentence[hit.end()..])
                    .is_some_and(|m| m.start() == 0);
            if !is_tech && !doc_flow {
                continue;
            }
        }
        out.push((hit.start(), hit.end(), word.to_string()));
    }
}

fn calque_saki_spans(sentence: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut offset = 0;
    while let Some(rel) = sentence[offset..].find('先') {
        let pos = offset + rel;
        let end = pos + '先'.len_utf8();
        offset = end;
        if pos == 0 {
            continue;
        }
        if sentence[end..]
            .chars()
            .next()
            .is_some_and(|c| is_kanji(c) || is_katakana(c))
        {
            continue;
        }
        let mut start = None;
        for &word in &CALQUE_SAKI_KANJI {
            if sentence[..pos].ends_with(word) {
                start = Some(pos - word.len());
                break;
            }
        }
        if start.is_none() {
            let before_chars: Vec<(usize, char)> =
                sentence[..pos].char_indices().rev().take(3).collect();
            if let Some(&(i1, c1)) = before_chars.first()
                && "しせげけめりちきぎびみいえねべれじ".contains(c1)
            {
                if let Some(&(i2, c2)) = before_chars.get(1) {
                    if is_kanji(c2) {
                        start = Some(i2);
                    } else if is_hiragana(c2)
                        && let Some(&(i3, c3)) = before_chars.get(2)
                        && is_kanji(c3)
                        && &sentence[i2..pos] != "より"
                    {
                        start = Some(i3);
                    }
                }
                let _ = i1;
            }
        }
        if let Some(s) = start
            && !is_noun_or_alnum_before(sentence, s)
        {
            spans.push((s, end));
        }
    }
    spans
}

fn has_org(sentence: &str) -> bool {
    if ["センター", "デスク", "担当", "事務局"]
        .iter()
        .any(|w| sentence.contains(w))
    {
        return true;
    }
    let chars: Vec<char> = sentence.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if "部課室係局班".contains(c)
            && i > 0
            && (is_kanji(chars[i - 1]) || is_katakana(chars[i - 1]))
            && !chars.get(i + 1).is_some_and(|&n| is_kanji(n))
        {
            return true;
        }
    }
    false
}

/// 型3: 英語の言い方を一語ずつ写した句
fn collect_type3(sentence: &str, doc_tech: bool, out: &mut Vec<(usize, usize, String)>) {
    if !CALQUE_PHRASE_HEAD.is_match(sentence) {
        return;
    }
    let mut tech: Option<bool> = None;
    let mut literal: Option<bool> = None;
    let mut hibiku = false;

    for &(name, ref re) in CALQUE_PHRASES.iter() {
        for hit in re.find_iter(sentence) {
            if matches!(name, "から効く" | "ときに効く")
                && KIKU_CONTEXT_ALL.find(sentence).is_some()
            {
                continue;
            }
            if name == "ときに効く" && CALQUE_ESTABLISHED_TYPE1.find(sentence).is_some() {
                continue;
            }
            if name == "ここで効くのが"
                && let Some(rel) = sentence[hit.start()..].find('効')
            {
                let verb_at = hit.start() + rel;
                if KIKU_LITERAL_SUBJECT.find(&sentence[..verb_at]).is_some()
                    || CALQUE_MATTERS_FOCUS
                        .find(&sentence[hit.end()..])
                        .is_some_and(|m| m.start() == 0)
                    || KIKU_CONTEXT_NEAR.find(sentence).is_some()
                    || KIKU_TIMING.find(sentence).is_some()
                {
                    continue;
                }
            }
            if name == "テーブルにある"
                && (CALQUE_TABLE_SUBJECT
                    .find(&sentence[..hit.start()])
                    .is_none()
                    || CALQUE_TABLE_ATTRIBUTIVE
                        .find(&sentence[hit.end()..])
                        .is_some_and(|m| m.start() == 0))
            {
                continue;
            }
            if name == "ときに効く" && !CALQUE_KIKU_DECIDE.is_match(sentence) {
                let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
                if !is_tech {
                    continue;
                }
            }
            if name == "に響く" {
                let is_lit =
                    *literal.get_or_insert_with(|| CALQUE_HIBIKU_LITERAL.is_match(sentence));
                if is_lit {
                    continue;
                }
                if ["料金", "費用", "コスト", "請求"]
                    .iter()
                    .any(|p| sentence[hit.range()].starts_with(p))
                {
                    let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
                    if !is_tech {
                        continue;
                    }
                }
                hibiku = true;
            }
            if name == "機械どうし" && !CALQUE_MACHINE_TALK.is_match(sentence) {
                continue;
            }
            if name == "書き込みが通る" && sentence[hit.range()].starts_with("アクセス")
            {
                let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
                if !is_tech {
                    continue;
                }
            }
            if name == "ターン"
                && (!CALQUE_TURN_CONTEXT.is_match(sentence) || CALQUE_TURN_GAME.is_match(sentence))
            {
                continue;
            }
            out.push((hit.start(), hit.end(), name.to_string()));
        }
    }

    if doc_tech && !hibiku && sentence.contains('全') {
        for hit in CALQUE_HIBIKU_ALL.find_iter(sentence) {
            if sentence[hit.range()].starts_with("全身") {
                continue;
            }
            let is_lit = *literal.get_or_insert_with(|| CALQUE_HIBIKU_LITERAL.is_match(sentence));
            let is_tech = *tech.get_or_insert_with(|| CALQUE_TECH.find(sentence).is_some());
            if is_lit || (!is_tech && !CALQUE_HIBIKU_MACHINE.is_match(sentence)) {
                break;
            }
            let rest = &sentence[hit.end()..];
            let after = rest.strip_prefix('た').unwrap_or(rest);
            if CALQUE_HIBIKU_ALL_NOUN
                .find(after)
                .is_some_and(|m| m.start() == 0)
                || ["渡", "わた", "ほど", "よう"]
                    .iter()
                    .any(|p| after.starts_with(p))
                || ["渡", "わた"].iter().any(|p| rest.starts_with(p))
            {
                continue;
            }
            if CALQUE_HIBIKU_ALL_LITERAL
                .find(sentence)
                .is_some_and(|m| m.end() <= hit.start())
            {
                continue;
            }
            out.push((hit.start(), hit.end(), "に響く".to_string()));
            break;
        }
    }
}

/// 型4: 英語の短い術語に当てた漢字1字の名詞（版・印・頭・枝・題・罫・段・門）
fn collect_type4(sentence: &str, out: &mut Vec<(usize, usize, String)>) {
    if sentence.contains('版') && CALQUE_VERSION_PUB.find(sentence).is_none() {
        for re in CALQUE_VERSION.iter() {
            if let Some(hit) = re.find(sentence) {
                out.push((hit.start(), hit.end(), "版".to_string()));
                break;
            }
        }
    }
    if sentence.contains('印')
        && CALQUE_MARK_CONTEXT.find(sentence).is_some()
        && let Some(hit) = CALQUE_MARK.find(sentence)
    {
        out.push((hit.start(), hit.end(), "印".to_string()));
    }
    if sentence.contains('頭')
        && let Some(hit) = CALQUE_HEAD.find(sentence)
    {
        out.push((hit.start(), hit.end(), "頭".to_string()));
    }
    if sentence.contains('枝') {
        if let Some(hit) = CALQUE_BRANCH_FORM.find(sentence) {
            out.push((hit.start(), hit.end(), "枝".to_string()));
        } else if CALQUE_BRANCH_CONTEXT.find(sentence).is_some()
            && let Some(hit) = CALQUE_BRANCH.find(sentence)
        {
            out.push((hit.start(), hit.end(), "枝".to_string()));
        }
    }
    if sentence.contains("の題")
        && let Some(hit) = CALQUE_TITLE.find(sentence)
    {
        out.push((hit.start(), hit.end(), "題".to_string()));
    }
    if sentence.contains('罫')
        && CALQUE_STYLE_CONTEXT.find(sentence).is_some()
        && let Some(hit) = CALQUE_RULE.find(sentence)
    {
        out.push((hit.start(), hit.end(), "罫".to_string()));
    }
    if sentence.contains('段') && !CALQUE_STAGE_RANK.is_match(sentence) {
        if let Some(hit) = CALQUE_STAGE_LABEL.find(sentence) {
            out.push((hit.start(), hit.end(), "段".to_string()));
        } else if CALQUE_STAGE_CONTEXT.find(sentence).is_some()
            && let Some(hit) = CALQUE_STAGE.find(sentence)
        {
            out.push((hit.start(), hit.end(), "段".to_string()));
        }
    }
    if sentence.contains('門')
        && CALQUE_GATE_CONTEXT.find(sentence).is_some()
        && let Some(hit) = CALQUE_GATE.find(sentence)
    {
        out.push((hit.start(), hit.end(), "門".to_string()));
    }
}

/// 型5: 英語の術語に2字以上の漢語を当てた名詞
fn collect_type5(sentence: &str, out: &mut Vec<(usize, usize, String)>) {
    for &(head, ref pattern, ref before, ref context) in CALQUE_TERMS_V300.iter() {
        if !sentence.contains(head) {
            continue;
        }
        if let Some(ctx) = context
            && ctx.find(sentence).is_none()
        {
            continue;
        }
        for hit in pattern.find_iter(sentence) {
            if let Some(bef) = before {
                let win_start = sentence[..hit.start()]
                    .char_indices()
                    .rev()
                    .nth(19)
                    .map_or(0, |(i, _)| i);
                if bef.find(&sentence[win_start..hit.start()]).is_none() {
                    continue;
                }
            }
            out.push((hit.start(), hit.end(), sentence[hit.range()].to_string()));
            break;
        }
    }
}

static V220_SENTENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^。．！？!?|｜]+[。．！？!?]*").unwrap());

const CALQUE_SUBJECTS_STR: &str = concat!(
    "ジョブ|処理|バッチ|サーバー|サーバ|システム|API|関数|スクリプト|キュー|ワーカー",
    "|プロセス|モジュール|設定|鍵|ミドルウェア|クライアント|ビルド|エージェント|フック|クエリ",
    "|チェック|インデックス|キャッシュ|ライブラリ|プログラム|アプリ|サービス|ツール|コマンド",
    "|パイプライン|ルーター|ロードバランサー|ゲートウェイ|プロキシ|データベース|DB|Webhook|ボット",
    "|クローラー|スケジューラー|コンテナ|ノード|クラスター|センサー|端末|デバイス|機器|装置",
    "|受信側|送信側|監視|ファイアウォール|フィルター|パーサー|コンパイラ|リンター|エンジン|ブラウザ",
    "|プラグイン|拡張機能|バックエンド|フロントエンド|テスト|体重計|計測器|cron|CI"
);

static CALQUE_SUBJECT_WORD: LazyLock<regress::Regex> = LazyLock::new(|| {
    let mut words: Vec<&str> = CALQUE_SUBJECTS_STR.split('|').collect();
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    regress::Regex::new(&format!(r"(?<![A-Za-z])(?:{})", words.join("|"))).unwrap()
});

static CALQUE_PERSON_EXT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:者|員|人|さん|様|さま|氏|チーム|部|課|室|班|係|担当|会社|社|陣|部門|部署)$",
    )
    .unwrap()
});

static CALQUE_PERSON_SUBJECT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:者|員|人|さん|様|さま|氏|チーム|部|課|室|班|係|担当|会社|社|陣|部門|部署|私|僕|わたし|ぼく|我々|皆さん|みなさん|お客様|彼|彼女|あなた)(?:は|が|も|こそ)",
    )
    .unwrap()
});

static CALQUE_VERBS: LazyLock<Vec<(char, &'static str, regress::Regex)>> = LazyLock::new(|| {
    let defs: [(char, &str, &str); 24] = [
        ('拾', "拾う", r"拾(?:う|い|わ|っ[てた]|え|お)"),
        ('引', "引き込む", r"引き込(?:む|み|ん|ま|め)"),
        (
            '引',
            "引く",
            r"(?<!差し)引(?:く|い[てた]|か(?:な|ず|れ)|き(?=[ぁ-ん])|け(?=[ぁ-ん]))",
        ),
        (
            '通',
            "通す",
            r"(?<!を)通(?:す|し(?=[ぁ-ん])|さ(?:な|ず|せ))",
        ),
        (
            '通',
            "通る",
            r"通(?:る|り(?=[ぁ-ん])(?![にのだでがはをもと])|ら(?:な|ず)|っ[てた]|れ(?=[ぁ-ん]))",
        ),
        (
            '効',
            "効く",
            r"効(?:く|き(?=[ぁ-ん])|か(?:な|ず)|い[てた]|け(?=[ぁ-ん]))",
        ),
        (
            '響',
            "響く",
            r"響(?:く|き(?=[ぁ-ん])|か(?:な|ず)|い[てた]|け(?=[ぁ-ん]))",
        ),
        (
            '足',
            "足す",
            r"足(?:す|し(?=[ぁ-ん])|さ(?:な|ず|れ)|せ(?=[ぁ-ん]))",
        ),
        ('抱', "抱える", r"抱え(?:る|て|た|ま|な|ず|込)"),
        ('見', "見張る", r"見張(?:る|り|っ[てた]|ら|れ)"),
        (
            '食',
            "食う",
            r"食(?:う|い(?=[ぁ-ん])|わ(?:な|ず|れ)|っ[てた])|食べ(?:る|て|た|ま|な|ず|られ)",
        ),
        ('受', "受け止める", r"受け止め"),
        ('み', "飲み込む", r"[飲呑]み込(?:む|み|ん|め|ま)"),
        ('覚', "覚える", r"覚え(?:る|て|た|ま|な|ず|させ|られ)"),
        ('忘', "忘れる", r"忘れ(?:る|て|た|ま|な|ず|られ)"),
        ('投', "投げる", r"投げ(?:る|て|た|ま|な|ず|込|つけ|られ)"),
        (
            '叩',
            "叩く",
            r"叩(?:く|き(?=[ぁ-ん])|か(?:な|ず|れ)|い[てた])",
        ),
        (
            '話',
            "話す",
            r"話(?:す|し(?=[ぁ-ん])|さ(?:な|ず)|せ(?=[ぁ-ん]))",
        ),
        ('喋', "喋る", r"喋(?:る|り|ら|っ[てた]|れ)"),
        ('助', "助ける", r"助け(?:る|て|た|ま|な|ず|られ)"),
        ('手', "手伝う", r"手伝(?:う|い|わ|っ[てた]|え)"),
        ('気', "気にする", r"気に(?:す|し|せ|さ)"),
        ('怒', "怒る", r"怒(?:る|り(?=ま)|ら|っ[てた])"),
        ('文', "文句を言う", r"文句を(?:言|い)"),
    ];
    defs.into_iter()
        .map(|(stem, name, pat)| (stem, name, regress::Regex::new(pat).unwrap()))
        .collect()
});

const CALQUE_COMPOUND_OK: [&str; 12] = [
    "引き込む",
    "抱える",
    "見張る",
    "受け止める",
    "飲み込む",
    "覚える",
    "忘れる",
    "投げる",
    "喋る",
    "助ける",
    "手伝う",
    "文句を言う",
];

static CALQUE_ESTABLISHED_TYPE1: LazyLock<regress::Regex> = LazyLock::new(|| {
    let adv = r"、?(?:(?:問題なく|最後まで|きちんと|しっかり|ちゃんと|なかなか|すべて|無事に|うまく|いつも|一度で|全部|全て|無事|まだ|もう|よく|正しく|必ず|全然)、?){0,2}";
    let pats = [
        format!(r"テスト(?:が|は|も){adv}通"),
        format!(r"テスト(?:一式)?[0-9０-９]*件?(?:が|は|も)(?:[0-9０-９]+件(?:とも|すべて)?|\s?[A-Za-z][\w.-]{{0,15}}\s?で)?{adv}\s?通"),
        format!(r"(?:ビルド|CI|コンパイル|審査|申請|予算|企画|法案|稟議|認証|筋|話|声|意見|理屈|名前|電気|電流)\s?(?:が|は|も){adv}通"),
        r"(?:ping|PING|Ping)\s*(?:が|は|も)\s*通".to_string(),
        r"疎通".to_string(),
        format!(r"(?:キャッシュ|インデックス|薬|ブレーキ|冷房|暖房|エアコン|設定|オプション|フラグ|権限|フック|上限)\s?(?:が|は|も){adv}効"),
        r"(?:設定|オプション|フラグ|権限|フック|上限|ルール|規則)\s?(?:が|は|も)、?[^。]{0,30}?に(?:も)?効".to_string(),
        r"(?:声|音|ノイズ|電波|信号|振動)を拾".to_string(),
        r"(?:誤り|誤字|脱字|表現|候補|エラー|警告|\u{9055}反|表記ゆれ|変更|差分)を[^。、]{0,6}拾".to_string(),
        r"から[^。、]{0,15}(?:額|数|値|分|量|費|料|金|点|[0-9０-９]+)を引(?:く|き|い|か)".to_string(),
        r"(?:線|辞書|くじ|クジ|風邪|かぜ|手|目|注意|関心|興味|気|幕|身|糸|尾|図|グラフ|罫線|下線|傍線|カーテン|ブラインド)を引".to_string(),
        r"落とし物を拾".to_string(),
        r"(?:例外|エラー|exception|Exception)を投げ".to_string(),
        r"(?:課題|問題|負債|リスク|不安|悩み|弱点|欠陥|バグ|不具合|矛盾)を(?:多く|いくつも|たくさん)?抱え".to_string(),
    ];
    regress::Regex::new(&pats.join("|")).unwrap()
});

static CALQUE_KANA_RUN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[ぁ-ん]*").unwrap());
static CALQUE_SUBJECT_BREAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[（()）「」『』→←]").unwrap());
const CALQUE_REQUEST: [&str; 11] = [
    "てください",
    "て下さい",
    "てくださ",
    "いでくださ",
    "いで下さ",
    "なさい",
    "ましょう",
    "てほしい",
    "て欲しい",
    "ていただ",
    "てもらえ",
];
const CALQUE_ATTRIBUTIVE_END: [&str; 12] = [
    "た", "る", "う", "く", "す", "つ", "む", "ぶ", "ぐ", "だ", "ない", "いる",
];

static CALQUE_PLACE_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"口|玄関|関所|関門|抜け道|裏道|通り道|合流|防波堤|砦|先").unwrap()
});
static CALQUE_PLACE_ALWAYS: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(r"受け口|(?:向け|用)の口|(?:出す|受ける|受け取る|返す|渡す|発行する)口(?=[はがをにでもへと、。]|$)")
        .unwrap()
});
static CALQUE_PLACE_CONTEXT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:入り?口|出口|窓口|玄関口?|関所|関門|裏口|勝手口|抜け道|裏道|通り道|合流地点|合流点|防波堤|砦)|の口(?=[はがをにでもへと、。]|$)",
    )
    .unwrap()
});
static CALQUE_PLACE_REAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:駅|正面|[東西南北]|番|建物|ビル|店|会場|公園|館|門|地下|トンネル|洞窟|港|校舎|病院|施設|部屋|通用|非常|改札|階段|空港|ホーム|ホール|劇場|球場|庭|家|屋敷|森|山|川|村|町|街|道|高速|本館|別館|棟|フロア|階|(?:サーバー?|マシン|コンピューター?|電算|計算機)(?:ルーム|室)|データセンター)の?$",
    )
    .unwrap()
});
static CALQUE_PLACE_REAL_DOC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:ルーム|室|センター|オフィス|倉庫|工場|店舗|売り場|ロビー|受付|玄関|フロント|(?:[東西南北]|正面|裏|表|反対|道路|線路)側|(?:駐車|駐輪|乗り|広|運動|工事)場|鉄|トイレ|学校|社屋|建屋|非常用|団地|園|マンション|通路)の?$",
    )
    .unwrap()
});
static CALQUE_ENTRY_WAIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"の前(?:の|(?:で|に)(?:は、?)?(?:お?待|集ま|並|立))").unwrap());
static CALQUE_PLACE_ORG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:部|課|室|係|局|センター|デスク|担当|相談|問い合わせ|問合せ|受付|事務所|事務局|総合|専用|役所|役場|銀行|郵便局|市役所|区役所|窓口|申請|手続き|手続)の?$",
    )
    .unwrap()
});
static CALQUE_MOUTH_REAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:人|彼|彼女|私|僕|子|犬|猫|魚|鳥|瓶|びん|袋|ボトル|缶|容器|鍋|壺|樽|筒|穴|管|ホース|川|洞窟|トンネル|火山|傷|蛇)の口$",
    )
    .unwrap()
});
static CALQUE_MOUTH_IDIOM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"口(?:に合|が(?:堅|固|軽|悪|うま|上手|重|滑|すべ|裂)|を(?:出|挟|はさ|開|ひら|閉|とざ|揃|そろ|つぐ|きく|利|割))",
    )
    .unwrap()
});
static CALQUE_TECH: LazyLock<regress::Regex> = LazyLock::new(|| {
    let mut words: Vec<&str> = CALQUE_SUBJECTS_STR.split('|').collect();
    words.extend([
        "データ",
        "URL",
        "リクエスト",
        "レスポンス",
        "接続",
        "通信",
        "トラフィック",
        "ログイン",
        "認証",
        "ポータル",
        "ページ",
        "画面",
        "サイト",
        "フォーム",
        "アドレス",
        "ポート",
        "エンドポイント",
        "ネットワーク",
        "テーブル",
        "ファイル",
        "ログ",
        "エラー",
        "通知",
        "CSV",
        "JSON",
        "HTTP",
        "送信",
        "受信",
        "集計",
        "決済",
        "リポジトリ",
        "コード",
        "メソッド",
        "クラス",
        "インターフェース",
        "SDK",
        "トークン",
        "パケット",
        "イベント",
        "メッセージ",
        "ドライブ",
        "チャンネル",
    ]);
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    regress::Regex::new(&format!(r"(?<![A-Za-z])(?:{})", words.join("|"))).unwrap()
});
static CALQUE_DOC_TECH_GENERAL: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    concat!(
        "画面 通知 メッセージ イベント サイト フォーム チャンネル ページ 送信 受信 ポータル アドレス ログイン 集計 決済 ",
        "ドライブ ファイル データ コード 設定 チェック テスト 監視 ツール サービス アプリ 端末 機器 装置 デバイス 処理 ",
        "センサー 体重計 計測器 エラー 鍵 テーブル クラス"
    )
    .split_whitespace()
    .collect()
});
static CALQUE_ENTRY_FLOW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:の前|を通|に通|へ通|に集め|へ集め|にまとめ|へまとめ|に届|へ届|で受け|を経由|から入)",
    )
    .unwrap()
});
static CALQUE_ENTRY_SUBJECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:要求|呼び出し|リクエスト|トラフィック|パケット|接続|通信)(?:は|も)").unwrap()
});
static CALQUE_CODE: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![A-Za-z])(?:モジュール|関数|クラス|API|エンドポイント|サーバー|サーバ|コード|ライブラリ|メソッド|インターフェース|SDK|ミドルウェア|プロキシ|ゲートウェイ)",
    )
    .unwrap()
});
const CALQUE_SAKI_KANJI: [&str; 7] = ["着地", "着弾", "漂着", "逃走", "終着", "着陸", "落下"];
static CALQUE_SAKI_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[年月日週間時分秒歩手里キロメートル]先$|[たうくるだつむぬぶぐす]先$").unwrap()
});
static CALQUE_ESTABLISHED_SAKI: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    concat!(
        "宛先 宛て先 送信先 受信先 保存先 接続先 連絡先 取引先 依存先 問い合わせ先 問合せ先 ",
        "回し先 割り振り先 振り分け先 立ち寄り先 働き先 通い先 務め先 引き合い先 取り寄せ先 借り先 貸し先 ",
        "問合わせ先 提出先 申請先 申込先 申し込み先 照会先 相談先 通報先 報告先 連携先 格納先 ",
        "出力先 入力先 書き込み先 読み込み先 書き出し先 取り込み先 移動先 移行先 遷移先 参照先 ",
        "呼び出し先 配信先 通知先 公開先 共有先 掲載先 展開先 導入先 設置先 登録先 記録先 保管先 ",
        "退避先 返却先 回収先 引き取り先 引き継ぎ先 譲渡先 売却先 取得先 利用先 適用先 反映先 ",
        "割り当て先 割当先 代入先 転送先 送付先 返送先 請求先 支払先 支払い先 振込先 振り込み先 ",
        "入金先 送金先 投資先 融資先 寄付先 預け先 預入先 勤務先 勤め先 所属先 配属先 委託先 ",
        "外注先 発注先 受注先 仕入先 仕入れ先 購入先 調達先 供給先 納品先 納入先 出荷先 配送先 ",
        "配達先 届け先 送り先 販売先 輸出先 輸入先 取材先 派遣先 出向先 転勤先 赴任先 就職先 ",
        "転職先 進学先 留学先 旅行先 出張先 訪問先 避難先 移住先 越し先 滞在先 宿泊先 行き先 ",
        "得意先 嫁ぎ先 落ち着き先 引受先 受け入れ先 受入先 実習先 研修先 見学先 紹介先 取次先 ",
        "接種先 通院先 入院先 搬送先 転院先 飛び先 戻り先 移し先 写し先 優先 通信先 同期先 ",
        "複製先 複写先 配置先 配備先 配布先 発行先 発送先 発信先 着信先 返信先 回答先 問合先 ",
        "移転先 移設先 転居先 引越先 誘導先 案内先 相手先 顧客先 契約先 提携先 協力先 加盟先 ",
        "参加先 出資先 移籍先 異動先 転属先 採用先 応募先 投稿先 寄稿先 掲示先 提供先 供与先 ",
        "貸与先 買収先 寄贈先 支援先 返金先 引落先 引き落とし先 外出先 観光先 持参先 届出先 ",
        "表示先 書込先 読込先 待避先 復元先 復旧先 切替先 置換先 変換先 変更先 更新先 追加先 ",
        "代替先 委任先 依頼先 請負先 受託先 移管先 電話先 通話先 玄関先 納め先 戻し先 預かり先 ",
        "付け先 込み先 出し先 入れ先 渡し先 継ぎ先 替え先 換え先 向け先 扱い先 一足先 ",
        "掛かり先 係り先 掛り先 修飾先 ",
        "少し先 一つ先 二つ先 三つ先 ひとつ先 以上先 以下先"
    )
    .split_whitespace()
    .collect()
});

static CALQUE_PHRASE_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"秒を取|分を取|時間を取|場所を取|ステップを取|意味を|針を|所有権を持|違いを作|手を伸ば|ライブに",
        r"|同じページ|水を試|透明に|ループを|ループに|駆動され|配達|大きな絵|インパクトを持|決定を作",
        r"|質問を持|真剣に取|目を保|テーブルに置|テーブルに載|テーブルに乗|テーブルに出|次のレベルに|機械|ターン",
        r"|レベルの|テーブルにあ|テーブルの上に|効|足す|足し|響|引|通"
    ))
    .unwrap()
});

static CALQUE_PHRASES: LazyLock<Vec<(&'static str, regress::Regex)>> = LazyLock::new(|| {
    let defs: [(&str, &str); 37] = [
        (
            "足すものがない",
            r"足すもの(?:が|は|も)(?:ない|ありません|なかった|ありませんでした|何もない)",
        ),
        ("価値を足す", r"価値を足"),
        ("失効が効く", r"失効が効"),
        (
            "から効く",
            r"(?:日|月|年|週|請求|分|回|以降|翌[日月週年]|来[月週年]|明日|今日|本日|次回)から効(?:く|き(?=[ぁ-ん])|い[てた])",
        ),
        (
            "時間を取る",
            r"(?<![0-9０-９])[0-9０-９]+(?:[.．][0-9０-９]+)?\s*(?:ミリ秒|秒|分|時間)を取(?:る|り|っ|ら)",
        ),
        (
            "意味をなす",
            r"意味を(?:なす|成す|なし|成し)(?!てい?な|ませ|えな|得な)",
        ),
        (
            "針を動かす",
            r"針を(?:ほとんど|大きく|少し|まったく|全く|あまり)?動か",
        ),
        ("ステップを取る", r"ステップを取"),
        (
            "所有権を持つ",
            r"(?:問題|課題|タスク|機能|サービス|障害|不具合|チケット|作業|プロジェクト|コード|モジュール)(?:に(?:は|ついては)|の)、?[^。]{0,12}所有権を持",
        ),
        ("違いを作る", r"違いを作"),
        (
            "手を伸ばす",
            r"(?:部|課|室|チーム|担当者?|窓口|サポート|事務局|私たち|弊社|当社|我々)(?:まで|に|へ)(?:お?気軽に)?手を伸ば",
        ),
        ("ライブになる", r"ライブに(?:な|し)"),
        (
            "同じページにいる",
            r"同じページ(?:の上)?に(?:い|立|そろ|揃)",
        ),
        ("水を試す", r"水を試"),
        (
            "透明に",
            r"(?:にとって|に対して|から見て|からは)透明に|透明に(?:行われ|動作|処理|移行|切り替|動|扱)",
        ),
        ("場所を取る", r"で場所を取(?:る|り|っ)"),
        ("ループを閉じる", r"ループを閉じ"),
        ("ループに入れる", r"ループに(?:入れ|入っ|加え)"),
        (
            "駆動される",
            r"(?:データ|数字|数値|指標|顧客|ユーザー|利用者|テスト|仕様)に駆動され",
        ),
        (
            "配達する",
            r"(?:数字|数値|結果|成果|価値|売上|利益|成長|体験)を配達",
        ),
        (
            "大きな絵",
            r"大きな絵(?:を|が|で|の中)(?![^。]*(?:描|画家|美術|展示|額|飾))",
        ),
        ("インパクトを持つ", r"インパクトを持"),
        ("決定を作る", r"決定を作"),
        ("質問を持つ", r"質問を持(?:っ|ち|つ)"),
        ("真剣に取る", r"真剣に取(?:る|り|っ|ら)"),
        ("目を保つ", r"目を保"),
        (
            "テーブルに置く",
            r"(?:案|提案|選択肢|アイデア|条件|議題)を[^。]{0,6}テーブルに(?:置|載せ|乗せ|出)",
        ),
        (
            "次のレベルに",
            r"次のレベルに(?:引き上げ|持っていく|押し上げ|連れて)",
        ),
        ("機械どうし", r"機械(?:どうし|同士)(?:の|で|が|は|を|に)"),
        (
            "ときに効く",
            r"(?:とき|際|場合|うえ|上)に(?:いちばん|特に|大きく|強く)?効(?:く|き(?=[ぁ-ん])|い[てた])",
        ),
        (
            "に響く",
            r"(?:クライアント|サーバー?|性能|応答|処理|ユーザー|利用者|ダッシュボード|システム|速度|画面|負荷|料金|費用|コスト|請求)(?:の[^。、]{0,6})?に(?:まで|も)?響(?:く|き|い|か)",
        ),
        (
            "データを引く",
            r"(?:データ|ログ|レコード|設定|履歴)を(?:[^。、]{0,6})?(?<![間割])(?<!差し)引(?:く|き(?![出継続受取渡伸上下ず合寄止戻抜締起換替])|い|か|け)",
        ),
        (
            "書き込みが通る",
            r"(?:書き込み|読み込み|書き換え|削除|更新|操作|アクセス)(?:も|が|は)(?:[^。、]{0,4}[ぁ-ん])?通(?:る|り(?=[ぁ-ん])(?![にのだでがはをもと])|っ|ら|れ)",
        ),
        (
            "ターン",
            r"(?:毎|(?<![0-9０-９一二三])[0-9０-９一二三]+|各|次の|前の|同じ)ターン(?![ァ-ヴー])",
        ),
        (
            "ここで効くのが",
            r"(?:ここで|そこで|このとき|その場面で|最後に|ここから)[、，,]?効(?:く|いてくる)の(?:が|は)",
        ),
        (
            "レベルの",
            r"(?:リポジトリ|プロジェクト|ワークスペース|組織|ファイル)\s?レベルの(?!高|低|差|違|向上|底上げ)(?=[一-龥々ァ-ヴーA-Za-z])",
        ),
        (
            "テーブルにある",
            r"(?<![一-龥々ァ-ヴーA-Za-z0-9\s　の])テーブル(?:の上)?に(?:あ(?:る|り)|載って|乗って|載せ|乗せ)",
        ),
    ];
    defs.into_iter()
        .map(|(name, pat)| (name, regress::Regex::new(pat).unwrap()))
        .collect()
});

static CALQUE_MATTERS_FOCUS: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(&format!(
        r"[、，,]?[^。、，,]{{0,8}}?(?:{KIKU_LITERAL_NEAR_STR}|{KIKU_LITERAL_SOFTWARE_STR})(?:です|でした|だ|だった|である)?[。．！!]*$"
    ))
    .unwrap()
});
static CALQUE_TABLE_SUBJECT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:(?<![答図草文])案|選択肢|提案|議題|条件)(?:は|が|も|だけが|こそ)[、，,]?[^。]{0,20}$",
    )
    .unwrap()
});
static CALQUE_TABLE_ATTRIBUTIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:いる|いた|おり)?[一-龥々ァ-ヴーA-Za-z0-9]").unwrap());
static CALQUE_TURN_CONTEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"指示|会話|依頼|プロンプト|モデル|エージェント|LLM|Claude|Codex|ツール|呼び出|読み込|応答|返答|トークン|コンテキスト|セッション")
        .unwrap()
});
static CALQUE_TURN_GAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"ゲーム|カード|山札|手札|プレイヤー|将棋|囲碁|チェス|手番|モンスター|敵|攻撃|対戦|駒|盤",
    )
    .unwrap()
});
static CALQUE_KIKU_DECIDE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"構成|設計|選ぶ|選び|決め|判断|見積|運用|導入|移行|方針|検討").unwrap()
});
static CALQUE_HIBIKU_LITERAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:心|胸|耳|琴線)に(?:まで|も)?響|(?:音|声|鐘|足音|歌)(?:が|は|も)").unwrap()
});
static CALQUE_HIBIKU_ALL: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(r"(?<![安完健保万不十])全(?!然|く|体として|体的)[^。、のをがは\s]{1,6}に(?:まで|も)?響(?:く|き|い|か)")
        .unwrap()
});
static CALQUE_HIBIKU_ALL_LITERAL: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:(?<![一-鿿])(?:話|音|声|歌|鐘|雷)|言葉|一言|スピーチ|訓示|あいさつ|挨拶|ニュース|演説|呼びかけ|呼び掛け|思い|想い|理念|名声|名曲|痛み|衝撃|振動|揺れ|アラーム|アラート|サイレン|警報|ベル|チャイム|ブザー|汽笛|放送|アナウンス|メロディー|うなり|着信|爆音|騒音|低音|足音|大声|拍手|歓声)(?:が|は|も)(?!け)",
    )
    .unwrap()
});
static CALQUE_HIBIKU_MACHINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:券売|貸出|貸し出し|発券|自販|自動販売|複合|印刷|洗濯|精算|改札|読取|読み取り|端末|飛行|旅客|撮影|計算|工作|送風|空調|掃除|乾燥|食洗|発電|充電|交換|配膳|給湯|注文|受付|両替|入金|出金|預け払い|搬送|仕分け|検品|梱包|包装|成形|射出|切削|溶接|検査|測定|計測|加工|[0-9０-９]+号)機|機械",
    )
    .unwrap()
});
static CALQUE_HIBIKU_ALL_NOUN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:[一-鿿ァ-ヴー]{0,3}(?:音|声|音量)|言葉|話|一言|スピーチ|訓示|あいさつ|挨拶|メッセージ|ニュース|演説|呼びかけ|呼び掛け|思い|想い|名前|名声|名曲|痛み|衝撃|振動|揺れ|アラーム|アラート|サイレン|警報|ベル|チャイム|ブザー|汽笛|放送|アナウンス|メロディー|うなり|鐘|歌|音楽|拍手|歓声)",
    )
    .unwrap()
});
static CALQUE_MACHINE_TALK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"通信|やり取り|やりとり|接続|データ|API|連携|認証|リクエスト|メッセージ|プロトコル|経路",
    )
    .unwrap()
});

static CALQUE_VERSION_PUB: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(&format!(
        r"{PUBLICATION_WORDS_STR}|版画|木版|活版|銅版|印刷|新聞|雑誌|刷|号|映画|吹き?替え|字幕|劇場|DVD|ブルーレイ|Blu-?ray|BD|ゲーム|コミック|漫画|マンガ|小説|写真集|楽譜|彫|刷り"
    ))
    .unwrap()
});
static CALQUE_VERSION: LazyLock<[regress::Regex; 2]> = LazyLock::new(|| {
    [
        regress::Regex::new(
            r"(?:(?<=[たいなる])|(?<=の)|(?<=同じ))版(?=[はがをにでのもへと、。（(\s]|から|まで|ごと|だけ|より|$)(?!を重ね|を組|を彫|を刷)",
        )
        .unwrap(),
        regress::Regex::new(
            r"(?<![一-龥々ァ-ヴーA-Za-z0-9０-９])(?<![A-Za-z0-9０-９][ 　])版(?:ごと|の(?:文字列?|番号|数字|名前|違い|差)|を(?:またい|分け|そろえ|揃え|固め))",
        )
        .unwrap(),
    ]
});
static CALQUE_MARK: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![一-龥々×○◎◆★☆▲△■□●◇◯※✓✔✕✖✗〇])(?<!焼き)(?<!バツ)(?<!マル)(?<!まる)(?<!チェック)(?<!という)(?<!示す)(?<!お)印(?![一-龥々])(?!として|の線|付近|の部分|の位置|のところ|す|され|さ|である|だった|を?押|鑑)",
    )
    .unwrap()
});
static CALQUE_MARK_CONTEXT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![A-Za-z])(?:lint|diff|check|CI|PR|info|warn|calque|規則|検査|検証|判定|推敲|レビュー|出力|ログ|レコード|フラグ|推量|引用|概数|直訳語|最終稿|(?:候補|記録|原文)(?![一-龥々]))",
    )
    .unwrap()
});
static CALQUE_HEAD: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![ァ-ヴー])(?:行|文|段落|項目|一覧|出力|リスト|ファイル|ログ|配列|キュー|表|節|章|ページ|見出し|箇条書き|並び|後半|前半|列挙|ブロック|コマンド|キー|パス|run|check|README|PR|プルリク|ブランチ|branch|main|master|手元|リモート|ローカル)\s?の頭(?![一-龥々])|(?<![一-龥々])頭の(?:一覧|行|[0-9０-９一二三四五六七八九十]+(?:行|件|字|文|個|項目)|数行|並び)(?![一-龥々])",
    )
    .unwrap()
});
static CALQUE_BRANCH: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(r"(?<![一-龥々〆ヵヶ])枝(?![一-龥々〆ヵヶ])").unwrap());
static CALQUE_BRANCH_CONTEXT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![A-Za-z])(?:git|Git|GitHub|main|master|rebase|worktree)(?![A-Za-z])|マージ(?!ン)|プルリク",
    )
    .unwrap()
});
static CALQUE_BRANCH_FORM: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(concat!(
        r"(?:(?<![一-龥々〆ヵヶァ-ヴー])(?:(?:作業|検証|修正)用|既定)|(?<![ァ-ヴー])(?:ローカル|リモート|デフォルト)",
        r"|コミット済み|レビュー中)の枝(?![一-龥々〆ヵヶ]|ばさみ|はさみ|バサミ|ハサミ|きり|ぶり|もの)",
        r"|(?<![一-龥々〆ヵヶ])枝(?:を切り替え|に(?:コミット(?!メント)|プッシュ(?![ァ-ヴー])|\s?push(?![A-Za-z])",
        r"|積(?:ん|む|み(?!重|上|あが|あげ|かさ|木|荷))))"
    ))
    .unwrap()
});
static CALQUE_TITLE: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:(?<![A-Za-z一-龥々〆ヵヶァ-ヴー])PR|(?<![A-Za-z])(?:プルリク(?:エスト)?|コミット|issue|Issue|イシュー|README))\s?の題(?![一-龥々〆ヵヶ])",
    )
    .unwrap()
});
static CALQUE_RULE: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(r"(?<![一-龥々〆ヵヶ])(?<!飾り)罫(?![一-龥々〆ヵヶ])").unwrap()
});
const CALQUE_STYLE_CONTEXT_STR: &str = r"(?<![A-Za-z])(?:CSS|border|px|HTML)(?![A-Za-z])";
static CALQUE_STYLE_CONTEXT: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(CALQUE_STYLE_CONTEXT_STR).unwrap());
static CALQUE_STAGE: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(concat!(
        r"第\s?[0-9０-９]+\s?段(?![一-龥々〆ヵヶ])",
        r"|(?<![一-龥々〆ヵヶ])各段(?![一-龥々〆ヵヶ])",
        r"|(?<![一-龥々〆ヵヶァ-ヴー0-9０-９A-Za-z])段(?=[A-ZＡ-Ｚ0-9０-９])",
        r"|(?<![A-Za-z0-9_-])[A-Za-z][A-Za-z0-9_-]+ ?段(?![一-龥々〆ヵヶ])",
        r"|(?:次|前|後|最初|最後)の段(?=[でにをはがのへも、。])",
        r"|(?<![こそあ])の段(?=[でにをはがへも、。])"
    ))
    .unwrap()
});
static CALQUE_STAGE_CONTEXT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![A-Za-z])(?:CI|pipeline|stage|job|build|lint|LLM|GPU|CPU|ETL)(?![A-Za-z])|パイプライン|ジョブ|ビルド|デプロイ|ワークフロー|前処理|後処理|推論|学習(?!塾)|抽出|検査|レビュー|スクリプト|エージェント",
    )
    .unwrap()
});
static CALQUE_STAGE_LABEL: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![一-龥々〆ヵヶァ-ヴー0-9０-９A-Za-zＡ-Ｚａ-ｚ])段(?:[A-ZＡ-Ｚ]|[0-9０-９]+)(?![A-Za-zＡ-Ｚａ-ｚ])",
    )
    .unwrap()
});
static CALQUE_STAGE_RANK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"碁|棋|段位|昇段|初段|有段|段級|級|柔道|剣道|空手|合気道|弓道|居合|薙刀|なぎなた|書道|茶道|華道|珠算|そろばん|師範|黒帯",
    )
    .unwrap()
});
static CALQUE_GATE: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:の|(?<![A-Za-z0-9_-])[A-Za-z][0-9_-]*[A-Za-z][A-Za-z0-9_-]*\s?)門(?![一-龥々〆ヵヶ])",
    )
    .unwrap()
});
static CALQUE_GATE_CONTEXT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<![A-Za-z])(?:CI|PR|lint|hook|review|merge)(?![A-Za-z])|レビュー|検査|フック|マージ(?!ン)|コミット(?!メント)|テスト",
    )
    .unwrap()
});

type TermV300 = (
    &'static str,
    regress::Regex,
    Option<regress::Regex>,
    Option<regress::Regex>,
);

static CALQUE_TERMS_V300: LazyLock<Vec<TermV300>> = LazyLock::new(|| {
    const NOT_KANJI: &str = r"(?<![一-龥々〆ヵヶ])";
    let defs: [(&str, String, Option<&str>, Option<&str>); 15] = [
        ("背景", r"背景実行".to_string(), None, None),
        (
            "背景",
            format!(r"{NOT_KANJI}背景(?=で(?:実行|走らせ|回し|動かし|待機))"),
            None,
            None,
        ),
        (
            "背景",
            format!(r"{NOT_KANJI}背景(?:ジョブ|タスク)"),
            None,
            None,
        ),
        (
            "基準線",
            format!(r"{NOT_KANJI}基準線"),
            None,
            Some(r"性能|処理時間|ベンチマーク"),
        ),
        (
            "時間窓",
            format!(r"{NOT_KANJI}時間窓"),
            None,
            Some(r"直近|集計|件数|ログ|メトリクス"),
        ),
        (
            "罫",
            format!(r"{NOT_KANJI}[上下左右]罫(?!線)(?![一-龥々〆ヵヶ])"),
            None,
            Some(CALQUE_STYLE_CONTEXT_STR),
        ),
        ("偽緑", r"偽緑".to_string(), None, None),
        ("根因", format!(r"{NOT_KANJI}根因"), None, None),
        (
            "生成器",
            r"(?<![一-龥々〆ヵヶァ-ヴー])生成器".to_string(),
            None,
            None,
        ),
        (
            "検査器",
            r"(?<![一-龥々〆ヵヶァ-ヴー])検査器".to_string(),
            Some(
                r"(?:入力|スキーマ|型|構文|書式|形式|値|引数|設定|JSON|YAML|XML|リクエスト|レスポンス|パラメーター?|フォーム)\s?の$",
            ),
            None,
        ),
        (
            "飛行中",
            format!(
                r"{NOT_KANJI}飛行中(?=の?(?:リクエスト|要求|ジョブ|タスク|書き込み|呼び出し|RPC|トランザクション))"
            ),
            None,
            None,
        ),
        (
            "見張り",
            r"見張り(?=の(?:ジョブ|プロセス|スクリプト))".to_string(),
            None,
            None,
        ),
        (
            "見張り",
            r"見張り".to_string(),
            Some(r"(?<![A-Za-z])(?:CI|cron|ジョブ|プロセス|ログ|サーバー|キュー)\s?の$"),
            None,
        ),
        (
            "台本",
            r"(?<![一-龥々〆ヵヶ])台本(?![一-龥々〆ヵヶ])(?=を(?:実行(?!委員)|走らせ))".to_string(),
            None,
            None,
        ),
        (
            "台本",
            r"(?<![一-龥々〆ヵヶ])台本(?![一-龥々〆ヵヶ])".to_string(),
            Some(r"(?<![A-Za-z])(?:シェル|bash|移行|デプロイ|ビルド|セットアップ|E2E|e2e)\s?の$"),
            None,
        ),
    ];
    defs.into_iter()
        .map(|(h, p, b, c)| {
            (
                h,
                regress::Regex::new(&p).unwrap(),
                b.map(|s| regress::Regex::new(s).unwrap()),
                c.map(|s| regress::Regex::new(s).unwrap()),
            )
        })
        .collect()
});
