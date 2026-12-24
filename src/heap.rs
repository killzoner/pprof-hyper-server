use anyhow::Result;

/// Returns the memory in use, in pprof format (gzipped protobuf).
pub(crate) fn dump_inuse() -> Result<Vec<u8>> {
    let prof_ctl = jemalloc_pprof::PROF_CTL.as_ref();

    match prof_ctl {
        None => Err(anyhow::anyhow!("heap profiling not activated")),
        Some(prof_ctl) => {
            let mut prof_ctl = prof_ctl.try_lock()?;

            if !prof_ctl.activated() {
                return Err(anyhow::anyhow!("heap profiling not activated"));
            }

            prof_ctl.dump_pprof()
        }
    }
}
