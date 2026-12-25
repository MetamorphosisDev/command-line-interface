mod battery;
mod cpu;
mod gpu;
mod memory;
mod network;
mod storage;

pub use battery::render_battery_panel;
pub use cpu::render_cpu_panel;
pub use gpu::render_gpu_panel;
pub use memory::render_memory_panel;
pub use network::render_network_panel;
pub use storage::render_storage;
