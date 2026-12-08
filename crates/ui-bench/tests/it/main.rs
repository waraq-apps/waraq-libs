//! The integration binary of waraq-ui-bench. It installs the counting allocator, so its tests can measure what the
//! library allocates.

use waraq_ui_bench::CountingAlloc;

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

mod default_fonts;
