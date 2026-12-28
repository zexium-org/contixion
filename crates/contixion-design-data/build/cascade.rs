use std::cmp::Reverse;

use super::*;

pub(super) fn build_index(rows: &[Row]) -> BuildResult<Index<'_>> {
    let mut by_uuid = HashMap::new();
    let mut by_concept: HashMap<&str, Vec<usize>> = HashMap::new();
    for (position, row) in rows.iter().enumerate() {
        if by_uuid.insert(row.uuid.as_str(), position).is_some() {
            return Err(format!("uuid が重複している: {}", row.uuid).into());
        }
        if let Some(concept) = &row.concept {
            by_concept
                .entry(concept.as_str())
                .or_default()
                .push(position);
        }
    }
    Ok(Index {
        by_uuid,
        by_concept,
    })
}

pub(super) fn find(parent: &mut [usize], mut node: usize) -> usize {
    while let Some(&up) = parent.get(node) {
        if up == node {
            break;
        }
        let grand = parent.get(up).copied().unwrap_or(up);
        if let Some(slot) = parent.get_mut(node) {
            *slot = grand;
        }
        node = grand;
    }
    node
}

pub(super) fn union(parent: &mut [usize], a: usize, b: usize) {
    let (root_a, root_b) = (find(parent, a), find(parent, b));
    if root_a != root_b
        && let Some(slot) = parent.get_mut(root_a.max(root_b))
    {
        *slot = root_a.min(root_b);
    }
}

/// 同じ conceptId、同じ `legacyKey`、または同じ構造化名のキーを持つ出力対象の行を 1 つのトークンにまとめる。
/// 成分は先頭の行の順に並び、各成分の行は文書順。
pub(super) fn build_components(rows: &[Row]) -> Vec<Vec<usize>> {
    let mut parent: Vec<usize> = (0..rows.len()).collect();
    let mut first_by_concept: HashMap<&str, usize> = HashMap::new();
    let mut first_by_legacy: HashMap<&str, usize> = HashMap::new();
    let mut first_by_key: HashMap<&str, usize> = HashMap::new();
    for (position, row) in rows.iter().enumerate().filter(|(_, row)| row.listed) {
        for (first, key) in [
            (&mut first_by_concept, row.concept.as_deref()),
            (&mut first_by_legacy, row.legacy.as_deref()),
            (&mut first_by_key, row.key.as_deref()),
        ] {
            let Some(key) = key else { continue };
            match first.get(key).copied() {
                Some(other) => union(&mut parent, position, other),
                None => {
                    first.insert(key, position);
                }
            }
        }
    }
    let mut slot_of_root: HashMap<usize, usize> = HashMap::new();
    let mut components: Vec<Vec<usize>> = Vec::new();
    for (position, _) in rows.iter().enumerate().filter(|(_, row)| row.listed) {
        let root = find(&mut parent, position);
        let slot = *slot_of_root.entry(root).or_insert_with(|| {
            components.push(Vec::new());
            components.len() - 1
        });
        if let Some(members) = components.get_mut(slot) {
            members.push(position);
        }
    }
    components
}

pub(super) fn matches(row: &Row, context: &Context) -> bool {
    row.modes
        .iter()
        .zip(context)
        .all(|(mode, wanted)| mode.as_deref().is_none_or(|m| m == *wanted))
}

/// 既定値でないモードを設定している数。
pub(super) fn specificity(row: &Row) -> usize {
    row.modes
        .iter()
        .zip(MODE_SETS)
        .filter(|&(mode, (_, _, default))| mode.as_deref().is_some_and(|m| m != default))
        .count()
}

/// 文脈と同じモードを設定している数。
pub(super) fn agreement(row: &Row, context: &Context) -> usize {
    row.modes
        .iter()
        .zip(context)
        .filter(|&(mode, wanted)| mode.as_deref() == Some(*wanted))
        .count()
}

pub(super) fn select(rows: &[Row], members: &[usize], context: &Context) -> Option<usize> {
    let mut best: Option<(usize, usize)> = None;
    for &position in members {
        let Some(row) = rows.get(position).filter(|row| matches(row, context)) else {
            continue;
        };
        let score = specificity(row);
        if best.is_none_or(|(top, _)| score > top) {
            best = Some((score, position));
        }
    }
    best.map(|(_, position)| position)
}

pub(super) fn literal<'a>(
    rows: &'a [Row],
    index: &Index<'_>,
    context: &Context,
    start: usize,
) -> Option<&'a Value> {
    let mut current = start;
    for _ in 0..MAX_ALIAS_DEPTH {
        let row = rows.get(current)?;
        if let Some(value) = &row.value {
            return Some(value);
        }
        let target = row.reference.as_deref()?;
        current = match index.by_uuid.get(target) {
            Some(&next) => next,
            None => index
                .by_concept
                .get(target)?
                .iter()
                .filter_map(|&position| {
                    rows.get(position)
                        .filter(|candidate| matches(candidate, context))
                        .map(|candidate| (position, candidate))
                })
                .max_by_key(|(_, candidate)| {
                    (
                        agreement(candidate, context),
                        Reverse(candidate.uuid.clone()),
                    )
                })
                .map(|(position, _)| position)?,
        };
    }
    None
}

pub(super) fn contexts() -> Vec<Context> {
    let [(_, colors, _), (_, scales, _), (_, contrasts, _)] = MODE_SETS;
    colors
        .iter()
        .flat_map(|&color| {
            scales.iter().flat_map(move |&scale| {
                contrasts
                    .iter()
                    .map(move |&contrast| [color, scale, contrast])
            })
        })
        .collect()
}

pub(super) fn simple_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}
