use waraq_gpu::{GpuContext, GpuFault, GpuJob, GpuJobOutcome, GpuProvider};

/// No-op dispatch for wiring tests; shared readback/composite providers live in sibling modules.
pub struct NoopProvider;

impl GpuProvider for NoopProvider {
    fn id(&self) -> &'static str {
        "waraq.noop"
    }

    fn run(&self, _ctx: &mut dyn GpuContext, job: &GpuJob) -> Result<GpuJobOutcome, GpuFault> {
        Ok(GpuJobOutcome { outputs: job.outputs.clone(), data: None })
    }
}
