//! `hh-sim farm` (183): a search batch's cases for conductor's remote workers
//! (`[remote]`, docs/experiments.md, *Farming a search*). A batch's arguments
//! (`search::arc::Batch`) name a vector, its neighborhood or not, and the seeds; case `i`
//! is plan `i / seeds`, seed `i % seeds`. Conductor's "seed range" is the case range:
//! `hh-sim farm <args> --seed F --games C --out O` writes cases F .. F + C, one line each,
//! byte for byte what the wasm bundle (`crates/hh-farm`) gives for the same range.

use hh_core::Config;

use crate::search::arc::{base_plan, Batch, START};

/// The baseline config, built in (the wasm bundle has no files; native uses the same text).
fn config() -> Result<Config, String> {
    Config::from_json(include_str!("../../../configs/baseline.json"))
}

/// Cases `first .. first + count` of the batch `args` names, one line each.
pub fn run_text(first: usize, count: usize, args: &str) -> Result<String, String> {
    let b = Batch::parse(&[args.to_string()])?;
    let config = config()?;
    let base = base_plan(b.axis)?;
    let end = (first + count).min(b.cases());
    let mut out = String::new();
    for i in first..end {
        out.push_str(&b.line(&config, &base, i)?);
    }
    Ok(out)
}

/// FNV-1a, 64 bits, as hex.
pub fn fnv(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// What a worker must reproduce before it gets cases: the rules revision, the content hash,
/// the plan file's hash and a hash of two short cases' lines.
pub fn fingerprint() -> Result<String, String> {
    let join = START.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    let text = run_text(0, 2, &format!("--axis humanist --plan {join} --seeds 1,2 --bank --max-ticks 400"))?;
    // The plan file too: native reads it from disk, the bundle has the copy it was built with.
    let plans = fnv(&crate::agents::plan::read_plans()?);
    Ok(format!("rules {} content {} plans {plans} cases {}", hh_core::RULES_REVISION, hh_core::content::content_hash(), fnv(&text)))
}

/// `hh-sim farm --fingerprint` | `hh-sim farm <batch args> --seed F --games C [--out O]`.
pub fn cli(args: &[String]) -> Result<String, crate::Fail> {
    use crate::Fail;
    if args.iter().any(|a| a == "--fingerprint") {
        return fingerprint().map(|f| f + "\n").map_err(Fail::Check);
    }
    let (mut first, mut count, mut out, mut rest) = (None, None, None, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        match a.as_str() {
            "--seed" => first = Some(val()?.parse::<usize>().map_err(|_| Fail::Usage("--seed: not a number".into()))?),
            "--games" => count = Some(val()?.parse::<usize>().map_err(|_| Fail::Usage("--games: not a number".into()))?),
            "--out" => out = Some(val()?),
            _ => rest.push(a.clone()),
        }
    }
    let (Some(first), Some(count)) = (first, count) else {
        return crate::usage("farm: --seed F --games C (the case range) and the batch's arguments, or --fingerprint".to_string());
    };
    let text = run_text(first, count, &rest.join(" ")).map_err(Fail::Check)?;
    match out {
        Some(path) => {
            if let Some(dir) = std::path::Path::new(&path).parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir).map_err(|e| Fail::Check(format!("{}: {e}", dir.display())))?;
            }
            std::fs::write(&path, &text).map_err(|e| Fail::Check(format!("{path}: {e}")))?;
            Ok(String::new())
        }
        None => Ok(text),
    }
}
