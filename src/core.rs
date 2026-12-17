//! ARA 1047 — Drinking Water Atlas core.
//! Fixed fictional sample points (deterministic demo data). Quality score
//! is a simple local index, not an official classification.

#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str, // spring | well | tap | reservoir | fountain
    pub x: f64,             // 0..100 map coordinates
    pub y: f64,
    pub quality: u32, // 0..100 local index
    pub chlorine: f64,
    pub ph: f64,
    pub turbidity: f64,
    pub sampled: &'static str,
}

pub const SOURCES: &[Source] = &[
    Source { id: "s01", name: "Fonte da Serra", kind: "spring", x: 14.0, y: 22.0, quality: 94, chlorine: 0.0, ph: 7.1, turbidity: 0.4, sampled: "2026-12-10" },
    Source { id: "s02", name: "Poço Central", kind: "well", x: 34.0, y: 58.0, quality: 81, chlorine: 0.3, ph: 7.4, turbidity: 0.9, sampled: "2026-12-09" },
    Source { id: "s03", name: "Torneira da Praça", kind: "tap", x: 52.0, y: 40.0, quality: 88, chlorine: 0.6, ph: 7.2, turbidity: 0.6, sampled: "2026-12-11" },
    Source { id: "s04", name: "Reservatório Norte", kind: "reservoir", x: 72.0, y: 18.0, quality: 76, chlorine: 0.5, ph: 7.6, turbidity: 1.8, sampled: "2026-12-08" },
    Source { id: "s05", name: "Chafariz do Parque", kind: "fountain", x: 63.0, y: 70.0, quality: 58, chlorine: 0.1, ph: 7.9, turbidity: 3.4, sampled: "2026-12-07" },
    Source { id: "s06", name: "Nascente do Vale", kind: "spring", x: 24.0, y: 82.0, quality: 91, chlorine: 0.0, ph: 6.9, turbidity: 0.5, sampled: "2026-12-10" },
    Source { id: "s07", name: "Poço da Escola", kind: "well", x: 84.0, y: 55.0, quality: 69, chlorine: 0.2, ph: 7.8, turbidity: 2.6, sampled: "2026-12-06" },
    Source { id: "s08", name: "Torneira do Mercado", kind: "tap", x: 45.0, y: 85.0, quality: 85, chlorine: 0.7, ph: 7.3, turbidity: 0.7, sampled: "2026-12-11" },
    Source { id: "s09", name: "Reservatório Sul", kind: "reservoir", x: 88.0, y: 86.0, quality: 73, chlorine: 0.4, ph: 7.5, turbidity: 2.1, sampled: "2026-12-08" },
    Source { id: "s10", name: "Fonte Antiga", kind: "fountain", x: 8.0, y: 48.0, quality: 44, chlorine: 0.0, ph: 8.2, turbidity: 5.8, sampled: "2026-12-05" },
];

#[derive(Clone, Debug, Default)]
pub struct Filter {
    pub kind: Option<String>,
    pub min_quality: u32,
}

pub fn quality_band(q: u32) -> &'static str {
    if q >= 85 { "good" } else if q >= 65 { "fair" } else { "poor" }
}

pub fn filter_sources(f: &Filter) -> Vec<&'static Source> {
    SOURCES
        .iter()
        .filter(|s| s.quality >= f.min_quality)
        .filter(|s| f.kind.as_deref().map_or(true, |k| k == "all" || k == s.kind))
        .collect()
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub avg_quality: f64,
    pub good: usize,
    pub fair: usize,
    pub poor: usize,
    pub best_id: Option<&'static str>,
}

pub fn summarize(list: &[&Source]) -> Summary {
    let count = list.len();
    let avg = if count == 0 {
        0.0
    } else {
        (list.iter().map(|s| s.quality as f64).sum::<f64>() / count as f64 * 10.0).round() / 10.0
    };
    Summary {
        count,
        avg_quality: avg,
        good: list.iter().filter(|s| quality_band(s.quality) == "good").count(),
        fair: list.iter().filter(|s| quality_band(s.quality) == "fair").count(),
        poor: list.iter().filter(|s| quality_band(s.quality) == "poor").count(),
        best_id: list.iter().max_by_key(|s| s.quality).map(|s| s.id),
    }
}

pub fn source_json(s: &Source) -> String {
    format!(
        "{{\"id\":\"{}\",\"name\":\"{}\",\"kind\":\"{}\",\"x\":{},\"y\":{},\"quality\":{},\"band\":\"{}\",\"chlorine_mg_l\":{},\"ph\":{},\"turbidity_ntu\":{},\"sampled\":\"{}\"}}",
        s.id, s.name, s.kind, s.x, s.y, s.quality, quality_band(s.quality),
        s.chlorine, s.ph, s.turbidity, s.sampled
    )
}

pub fn result_json(f: &Filter) -> String {
    let list = filter_sources(f);
    let sum = summarize(&list);
    let items: Vec<String> = list.iter().map(|s| source_json(s)).collect();
    format!(
        "{{\"reference_date\":\"2026-12-17\",\"count\":{},\"avg_quality\":{},\"good\":{},\"fair\":{},\"poor\":{},\"best_id\":{},\"sources\":[{}]}}",
        sum.count,
        sum.avg_quality,
        sum.good,
        sum.fair,
        sum.poor,
        sum.best_id.map_or("null".to_string(), |id| format!("\"{}\"", id)),
        items.join(",")
    )
}

/// Minimal extractor for the two filter fields (no external crates).
pub fn parse_filter(json: &str) -> Result<Filter, String> {
    let mut f = Filter::default();
    if let Some(pos) = json.find("\"kind\"") {
        let rest = &json[pos + 6..];
        if let Some(start) = rest.find('"') {
            // first quote pair after ':' is the value
            let after_colon = rest[start..].trim_start_matches(['"', ':', ' ']);
            if let Some(end) = after_colon.find('"') {
                let kind = &after_colon[..end];
                if !["all", "spring", "well", "tap", "reservoir", "fountain"].contains(&kind) {
                    return Err(format!("unknown kind: {}", kind));
                }
                f.kind = Some(kind.to_string());
            }
        }
    }
    if let Some(pos) = json.find("\"min_quality\"") {
        let rest = &json[pos + 13..];
        let digits: String = rest
            .trim_start_matches([':', ' '])
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !digits.is_empty() {
            f.min_quality = digits.parse().map_err(|_| "bad min_quality".to_string())?;
            if f.min_quality > 100 {
                return Err("min_quality must be between 0 and 100".to_string());
            }
        }
    }
    Ok(f)
}
