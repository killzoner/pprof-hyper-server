use anyhow::Result;
use jemalloc_pprof::{JemallocProfCtl, StackProfile};

struct MemoryConfig {
    sample_type: &'static str,
    profile: fn(&mut JemallocProfCtl) -> Result<StackProfile>,
}

/// Returns the memory in use, in pprof format (gzipped protobuf).
#[cfg(feature = "pprof_heap_inuse")]
pub(crate) fn dump_inuse() -> Result<Vec<u8>> {
    dump(MemoryConfig {
        sample_type: "inuse_space",
        profile: JemallocProfCtl::dump_profile,
    })
}

/// Returns all allocations since the start, in pprof format (gzipped protobuf). Needs `prof_accum:true`.
#[cfg(feature = "pprof_heap_alloc")]
pub(crate) fn dump_alloc() -> Result<Vec<u8>> {
    dump(MemoryConfig {
        sample_type: "alloc_space",
        profile: alloc_profile,
    })
}

fn dump(config: MemoryConfig) -> Result<Vec<u8>> {
    let Some(prof_ctl) = jemalloc_pprof::PROF_CTL.as_ref() else {
        anyhow::bail!("heap profiling not activated");
    };
    let mut prof_ctl = prof_ctl.try_lock()?;
    anyhow::ensure!(prof_ctl.activated(), "heap profiling not activated");

    let mut profile = (config.profile)(&mut prof_ctl)?;
    // a stack with 0 objects has a NaN weight (0 / 0), and to_pprof panics on NaN
    profile.stacks.retain(|(stack, _)| !stack.weight.is_nan());
    Ok(profile.to_pprof((config.sample_type, "bytes"), ("space", "bytes"), None))
}

/// `parse_jeheap` reads only the live counts: replace them with the total ones.
#[cfg(feature = "pprof_heap_alloc")]
fn alloc_profile(prof_ctl: &mut JemallocProfCtl) -> Result<StackProfile> {
    use regex::Regex;
    use std::sync::LazyLock;

    // t*: live_count: live_bytes [total_count: total_bytes]
    static COUNTS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"t\*: .* \[(?<total>.*)\]").expect("valid regex"));

    let dump = std::io::read_to_string(prof_ctl.dump()?)?;
    let totals = COUNTS.replace_all(&dump, "t*: $total");
    let profile = pprof_util::parse_jeheap(totals.as_bytes(), mappings::MAPPINGS.as_deref())?;
    // all totals are 0 without prof_accum
    anyhow::ensure!(
        profile
            .stacks
            .iter()
            .any(|(stack, _)| !stack.weight.is_nan()),
        "no sample, is prof_accum:true in malloc_conf?"
    );
    Ok(profile)
}
