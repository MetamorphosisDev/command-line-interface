pub mod battery;
pub mod cpu;
pub mod gpu;
pub mod memory;
pub mod network;
pub mod process;
pub mod storage;

pub use battery::render_battery_page;
pub use cpu::render_cpu_page;
pub use gpu::render_gpu_page;
pub use memory::render_memory_page;
pub use network::render_network_page;
pub use process::render_process_page;
pub use storage::render_storage_page;
