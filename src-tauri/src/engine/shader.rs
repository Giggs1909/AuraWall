use serde::Serialize;

pub struct ShaderDef {
    pub id: &'static str,
    pub name: &'static str,
    pub keywords: &'static [&'static str],
    pub source: &'static str,
}

/// The six built-in live wallpapers (Step 3). Each file is self-contained WGSL.
pub const SHADERS: &[ShaderDef] = &[
    ShaderDef {
        id: "kala",
        name: "Kala",
        keywords: &["aurora", "kala", "borealis", "northern lights"],
        source: include_str!("../../../src/wallpapers/kala.wgsl"),
    },
    ShaderDef {
        id: "hujan",
        name: "Hujan",
        keywords: &["hujan", "rain", "gerimis", "drizzle", "badai", "storm"],
        source: include_str!("../../../src/wallpapers/hujan.wgsl"),
    },
    ShaderDef {
        id: "ripples",
        name: "Ripples",
        keywords: &["ripples", "ripple", "air", "water", "ombak", "wave"],
        source: include_str!("../../../src/wallpapers/ripples.wgsl"),
    },
    ShaderDef {
        id: "pasir",
        name: "Pasir",
        keywords: &["pasir", "sand", "hourglass", "jam pasir"],
        source: include_str!("../../../src/wallpapers/pasir.wgsl"),
    },
    ShaderDef {
        id: "api",
        name: "Api",
        keywords: &["api", "fire", "nyala", "flame", "bara", "ember"],
        source: include_str!("../../../src/wallpapers/api.wgsl"),
    },
    ShaderDef {
        id: "kertas",
        name: "Kertas",
        keywords: &["kertas", "paper", "origami", "lipat", "fold", "lipatan"],
        source: include_str!("../../../src/wallpapers/kertas.wgsl"),
    },
];

pub fn find(id: &str) -> Option<&'static ShaderDef> {
    SHADERS
        .iter()
        .find(|s| s.id.eq_ignore_ascii_case(id) || s.name.eq_ignore_ascii_case(id))
}

/// Built-in minimal shader used when a user/generated WGSL source fails to compile.
pub const FALLBACK_WGSL: &str = r#"
struct AuraUniforms {
  time: f32,
  precipitation: f32,
  energy: f32,
  scroll: f32,
  hour: f32,
  click_time: f32,
  _pad0: f32,
  _pad1: f32,
  resolution: vec2f,
  cursor: vec2f,
  click: vec2f,
  extra: vec2f,
  sand: f32,
  _pad3: f32,
  _pad4: f32,
}
@group(0) @binding(0) var<uniform> u: AuraUniforms;

struct VSOut {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VSOut {
  var pts = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
  let xy = pts[vi];
  var o: VSOut;
  o.pos = vec4f(xy, 0.0, 1.0);
  o.uv = vec2f(xy.x * 0.5 + 0.5, 0.5 - xy.y * 0.5);
  return o;
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let g = mix(vec3f(0.04, 0.05, 0.08), vec3f(0.09, 0.11, 0.16), in.uv.y + u.time * 0.0);
  return vec4f(g, 1.0);
}
"#;

pub struct Template {
    pub id: &'static str,
    pub base: &'static str,
    #[allow(dead_code)]
    pub label: &'static str,
    pub keywords: &'static [&'static str],
    pub accent: [f32; 3],
    pub col_a: [f32; 3],
    pub col_b: [f32; 3],
    pub intensity: f32,
}

pub const TEMPLATES: &[Template] = &[
    Template {
        id: "kala-senja",
        base: "kala",
        label: "Aurora Senja",
        keywords: &["aurora", "kala", "borealis", "senja", "sunset", "dusk", "langit", "sky", "malam", "night", "bintang", "star"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.16, 0.85, 0.72],
        col_b: [0.05, 0.12, 0.32],
        intensity: 1.0,
    },
    Template {
        id: "kala-dingin",
        base: "kala",
        label: "Aurora Dingin",
        keywords: &["dingin", "cold", "es", "ice", "beku", "frozen", "salju", "snow", "winter", "musim dingin"],
        accent: [0.50, 0.85, 1.0],
        col_a: [0.35, 0.95, 0.80],
        col_b: [0.03, 0.08, 0.20],
        intensity: 1.0,
    },
    Template {
        id: "kala-emas",
        base: "kala",
        label: "Aurora Emas",
        keywords: &["emas", "gold", "golden", "kuning", "yellow", "fajar", "sunrise", "matahari", "sun", "madu"],
        accent: [1.0, 0.82, 0.40],
        col_a: [1.0, 0.62, 0.26],
        col_b: [0.12, 0.06, 0.08],
        intensity: 1.05,
    },
    Template {
        id: "kala-hijau",
        base: "kala",
        label: "Aurora Hijau",
        keywords: &["hijau", "green", "lime", "emerald", "zamrud", "hutan", "forest"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.35, 0.95, 0.45],
        col_b: [0.03, 0.14, 0.10],
        intensity: 1.0,
    },
    Template {
        id: "hujan-malam",
        base: "hujan",
        label: "Hujan Malam",
        keywords: &["hujan", "rain", "malam", "night", "badai", "storm", "deras", "lebat", "petir", "thunder"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.62, 0.86, 0.96],
        col_b: [0.05, 0.10, 0.20],
        intensity: 1.0,
    },
    Template {
        id: "hujan-kota",
        base: "hujan",
        label: "Hujan Kota",
        keywords: &["kota", "city", "neon", "lampu", "street", "jalan", "urban", "metropolis", "gedung", "building"],
        accent: [1.0, 0.72, 0.02],
        col_a: [0.95, 0.78, 0.45],
        col_b: [0.07, 0.05, 0.12],
        intensity: 1.05,
    },
    Template {
        id: "hujan-pagi",
        base: "hujan",
        label: "Hujan Pagi",
        keywords: &["pagi", "morning", "cerah", "sunny", "kabut", "mist", "fog", "sejuk"],
        accent: [1.0, 0.55, 0.26],
        col_a: [0.78, 0.90, 0.95],
        col_b: [0.16, 0.24, 0.32],
        intensity: 1.1,
    },
    Template {
        id: "ripples-laut",
        base: "ripples",
        label: "Ripples Laut",
        keywords: &["ripples", "ripple", "laut", "sea", "ocean", "samudra", "ombak", "kolam", "pool", "air", "water", "pantai", "beach"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.45, 0.80, 0.95],
        col_b: [0.03, 0.10, 0.18],
        intensity: 1.0,
    },
    Template {
        id: "ripples-embun",
        base: "ripples",
        label: "Ripples Embun",
        keywords: &["embun", "dew", "pagi", "morning", "daun", "leaf", "tenang", "calm", "hijau", "green"],
        accent: [1.0, 0.70, 0.28],
        col_a: [0.62, 0.92, 0.72],
        col_b: [0.04, 0.14, 0.10],
        intensity: 1.0,
    },
    Template {
        id: "ripples-lava",
        base: "ripples",
        label: "Ripples Lava",
        keywords: &["lava", "magma", "panas", "hot", "merah", "red", "vulkanik", "volcano", "gunung berapi"],
        accent: [1.0, 0.23, 0.12],
        col_a: [1.0, 0.62, 0.18],
        col_b: [0.12, 0.02, 0.01],
        intensity: 1.15,
    },
    Template {
        id: "pasir-gurun",
        base: "pasir",
        label: "Pasir Gurun",
        keywords: &["pasir", "sand", "hourglass", "jam pasir", "gurun", "desert", "waktu", "time", "padang"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.95, 0.80, 0.52],
        col_b: [0.10, 0.16, 0.22],
        intensity: 1.0,
    },
    Template {
        id: "pasir-senja",
        base: "pasir",
        label: "Pasir Senja",
        keywords: &["senja", "sunset", "jingga", "orange", "tembaga", "copper", "terakota", "terracotta"],
        accent: [1.0, 0.48, 0.24],
        col_a: [0.98, 0.72, 0.55],
        col_b: [0.16, 0.08, 0.12],
        intensity: 1.05,
    },
    Template {
        id: "api-unung",
        base: "api",
        label: "Api Unggun",
        keywords: &["fire", "campfire", "unggun", "kayu", "wood", "bakar", "flame", "unggun api"],
        accent: [1.0, 0.42, 0.17],
        col_a: [1.0, 0.82, 0.40],
        col_b: [0.23, 0.05, 0.02],
        intensity: 1.0,
    },
    Template {
        id: "api-biru",
        base: "api",
        label: "Api Biru",
        keywords: &["biru", "blue", "gas", "obor", "torch", "elpiji"],
        accent: [0.18, 0.61, 1.0],
        col_a: [0.62, 0.92, 1.0],
        col_b: [0.02, 0.06, 0.16],
        intensity: 1.05,
    },
    Template {
        id: "api-hijau",
        base: "api",
        label: "Api Hijau",
        keywords: &["hijau", "green", "racun", "poison", "gaib", "magic", "mistis"],
        accent: [0.21, 0.88, 0.48],
        col_a: [0.80, 1.0, 0.62],
        col_b: [0.02, 0.08, 0.04],
        intensity: 1.05,
    },
    Template {
        id: "api-merah",
        base: "api",
        label: "Api Merah",
        keywords: &["merah", "red", "iblis", "demon", "neraka", "hell", "magma"],
        accent: [1.0, 0.18, 0.18],
        col_a: [1.0, 0.55, 0.30],
        col_b: [0.16, 0.02, 0.02],
        intensity: 1.1,
    },
    Template {
        id: "kertas-linen",
        base: "kertas",
        label: "Kertas Linen",
        keywords: &["kertas", "paper", "linen", "krem", "cream", "tulis", "buku", "book", "origami", "lipat", "fold", "lipatan"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.94, 0.90, 0.82],
        col_b: [0.34, 0.27, 0.22],
        intensity: 1.0,
    },
    Template {
        id: "kertas-kraft",
        base: "kertas",
        label: "Kertas Kraft",
        keywords: &["kraft", "coklat", "brown", "daur ulang", "recycled", "kardus", "cardboard", "vintage", "retro"],
        accent: [1.0, 0.42, 0.17],
        col_a: [0.78, 0.62, 0.42],
        col_b: [0.20, 0.12, 0.07],
        intensity: 0.98,
    },
    Template {
        id: "kertas-biru",
        base: "kertas",
        label: "Kertas Biru",
        keywords: &["biru", "blue", "indigo", "nila", "tinta", "ink", "denim", "biru muda"],
        accent: [1.0, 0.54, 0.24],
        col_a: [0.78, 0.86, 0.95],
        col_b: [0.10, 0.20, 0.42],
        intensity: 1.0,
    },
    Template {
        id: "kertas-sakura",
        base: "kertas",
        label: "Kertas Sakura",
        keywords: &["sakura", "pink", "merah muda", "bunga", "flower", "blossom", "musim semi", "spring", "jepang", "japan"],
        accent: [1.0, 0.42, 0.60],
        col_a: [0.98, 0.88, 0.90],
        col_b: [0.42, 0.22, 0.28],
        intensity: 1.0,
    },
];

#[derive(Debug, Serialize)]
pub struct GenerateResult {
    pub matched: bool,
    pub template: Option<String>,
    pub source: Option<String>,
    pub suggestions: Vec<String>,
}

fn tokens(prompt_lc: &str) -> Vec<&str> {
    prompt_lc
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect()
}

fn keyword_hit(toks: &[&str], prompt_lc: &str, kw: &str) -> bool {
    if kw.contains(' ') {
        prompt_lc.contains(kw)
    } else {
        toks.iter()
            .any(|t| *t == kw || (kw.len() >= 4 && t.starts_with(kw)))
    }
}

fn render_template(base_src: &str, t: &Template) -> String {
    let start = base_src.find("// @params begin").expect("params begin marker");
    let end_marker = "// @params end";
    let end = base_src.find(end_marker).expect("params end marker") + end_marker.len();
    let block = format!(
        "// @params begin\nconst ACCENT: vec3f = vec3f({:.3}, {:.3}, {:.3});\nconst COL_A: vec3f = vec3f({:.3}, {:.3}, {:.3});\nconst COL_B: vec3f = vec3f({:.3}, {:.3}, {:.3});\nconst INTENSITY: f32 = {:.2};\n// @params end",
        t.accent[0], t.accent[1], t.accent[2],
        t.col_a[0], t.col_a[1], t.col_a[2],
        t.col_b[0], t.col_b[1], t.col_b[2],
        t.intensity
    );
    let mut out = String::with_capacity(base_src.len() + block.len());
    out.push_str(&base_src[..start]);
    out.push_str(&block);
    out.push_str(&base_src[end..]);
    out
}

/// Match a free-form prompt against the 20 templates. Unclear prompts return 3 suggestions.
pub fn generate(prompt: &str) -> GenerateResult {
    let prompt_lc = prompt.to_lowercase();
    let toks = tokens(&prompt_lc);
    let mut best: Option<(usize, f32)> = None;

    for (i, t) in TEMPLATES.iter().enumerate() {
        let mut score = 0.0f32;
        if let Some(base) = find(t.base) {
            for kw in base.keywords {
                if keyword_hit(&toks, &prompt_lc, kw) {
                    score += 1.0;
                }
            }
            if toks.iter().any(|x| *x == t.base) {
                score += 1.0;
            }
        }
        for kw in t.keywords {
            if keyword_hit(&toks, &prompt_lc, kw) {
                score += if kw.contains(' ') { 1.5 } else { 1.0 };
            }
        }
        if score > 0.0 && best.map_or(true, |(_, b)| score > b) {
            best = Some((i, score));
        }
    }

    match best {
        Some((i, _)) => {
            let t = &TEMPLATES[i];
            let base = find(t.base).expect("template base shader exists");
            GenerateResult {
                matched: true,
                template: Some(t.id.to_string()),
                source: Some(render_template(base.source, t)),
                suggestions: Vec::new(),
            }
        }
        None => GenerateResult {
            matched: false,
            template: None,
            source: None,
            suggestions: vec![
                "Aurora hijau di langit malam".to_string(),
                "Hujan deras di kota".to_string(),
                "Api unggun biru yang tenang".to_string(),
            ],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate(src: &str, label: &str) {
        let module = naga::front::wgsl::parse_str(src)
            .unwrap_or_else(|e| panic!("{label}: WGSL parse error: {}", e.emit_to_string(src)));
        let mut v = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        v.validate(&module)
            .unwrap_or_else(|e| panic!("{label}: WGSL validation error: {e:?}"));
    }

    #[test]
    fn shaders_templates_and_fallback_are_valid_wgsl() {
        assert_eq!(SHADERS.len(), 6);
        assert_eq!(TEMPLATES.len(), 20);
        for s in SHADERS {
            validate(s.source, s.id);
        }
        validate(FALLBACK_WGSL, "fallback");
        for t in TEMPLATES {
            let base = find(t.base).unwrap();
            let src = render_template(base.source, t);
            validate(&src, t.id);
            assert!(src.contains(&format!("{:.3}", t.col_a[0])), "{} params applied", t.id);
        }
    }

    #[test]
    fn prompt_matching_and_suggestions() {
        let rain = generate("rain in Kudus, night");
        assert!(rain.matched);
        assert_eq!(rain.template.as_deref(), Some("hujan-malam"));
        assert!(rain.source.unwrap().contains("Hujan"));

        let kala = generate("aurora di langit");
        assert_eq!(kala.template.as_deref(), Some("kala-senja"));

        let blue_fire = generate("api biru");
        assert_eq!(blue_fire.template.as_deref(), Some("api-biru"));

        let unclear = generate("resep rendang sapi");
        assert!(!unclear.matched);
        assert!(unclear.source.is_none());
        assert_eq!(unclear.suggestions.len(), 3);

        let empty = generate("");
        assert!(!empty.matched);
        assert_eq!(empty.suggestions.len(), 3);
    }
}
