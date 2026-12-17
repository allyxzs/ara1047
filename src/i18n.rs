//! Trilingual UI dictionary — same key set in en/pt/es (tested).

pub const EN: &[(&str, &str)] = &[
    ("title", "Drinking Water Atlas"),
    ("subtitle", "A clickable water map: springs, wells, taps and reservoirs with quality cards."),
    ("all", "All sources"), ("spring", "Springs"), ("well", "Wells"), ("tap", "Taps"),
    ("reservoir", "Reservoirs"), ("fountain", "Fountains"),
    ("min_quality", "Minimum quality"), ("sources", "sources"), ("average", "average quality"),
    ("good", "good"), ("fair", "fair"), ("poor", "poor"),
    ("chlorine", "Chlorine"), ("ph", "pH"), ("turbidity", "Turbidity"), ("sampled", "Sampled"),
    ("quality", "Quality index"), ("pick", "Tap a point on the map to see its card."),
    ("demo", "Reset filters"),
    ("note", "Demo atlas with fictional fixed points. The quality index is a simple local score, not an official classification; always check your utility/health authority for real water safety."),
    ("local", "Local & private · 127.0.0.1:10470 · no cloud"),
];
pub const PT: &[(&str, &str)] = &[
    ("title", "Atlas de Água Potável"),
    ("subtitle", "Um mapa hídrico clicável: nascentes, poços, torneiras e reservatórios com fichas de qualidade."),
    ("all", "Todas as fontes"), ("spring", "Nascentes"), ("well", "Poços"), ("tap", "Torneiras"),
    ("reservoir", "Reservatórios"), ("fountain", "Chafarizes"),
    ("min_quality", "Qualidade mínima"), ("sources", "fontes"), ("average", "qualidade média"),
    ("good", "boa"), ("fair", "regular"), ("poor", "ruim"),
    ("chlorine", "Cloro"), ("ph", "pH"), ("turbidity", "Turbidez"), ("sampled", "Coletada em"),
    ("quality", "Índice de qualidade"), ("pick", "Toque num ponto do mapa para ver a ficha."),
    ("demo", "Limpar filtros"),
    ("note", "Atlas demo com pontos fictícios fixos. O índice de qualidade é uma pontuação local simples, não classificação oficial; para segurança real da água, consulte a concessionária/vigilância sanitária."),
    ("local", "Local e privado · 127.0.0.1:10470 · sem nuvem"),
];
pub const ES: &[(&str, &str)] = &[
    ("title", "Atlas de Agua Potable"),
    ("subtitle", "Un mapa hídrico clicable: manantiales, pozos, grifos y embalses con fichas de calidad."),
    ("all", "Todas las fuentes"), ("spring", "Manantiales"), ("well", "Pozos"), ("tap", "Grifos"),
    ("reservoir", "Embalses"), ("fountain", "Fuentes"),
    ("min_quality", "Calidad mínima"), ("sources", "fuentes"), ("average", "calidad media"),
    ("good", "buena"), ("fair", "regular"), ("poor", "mala"),
    ("chlorine", "Cloro"), ("ph", "pH"), ("turbidity", "Turbidez"), ("sampled", "Muestreada"),
    ("quality", "Índice de calidad"), ("pick", "Toca un punto del mapa para ver su ficha."),
    ("demo", "Limpiar filtros"),
    ("note", "Atlas demo con puntos ficticios fijos. El índice de calidad es una puntuación local simple, no una clasificación oficial; para seguridad real del agua, consulta a la empresa de agua/autoridad sanitaria."),
    ("local", "Local y privado · 127.0.0.1:10470 · sin nube"),
];

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn i18n_json() -> String {
    let mut out = String::from("{");
    for (i, (lang, dict)) in [("en", EN), ("pt", PT), ("es", ES)].iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&format!("\"{}\":{{", lang));
        for (j, (k, v)) in dict.iter().enumerate() {
            if j > 0 { out.push(','); }
            out.push_str(&format!("\"{}\":\"{}\"", k, esc(v)));
        }
        out.push('}');
    }
    out.push('}');
    out
}
