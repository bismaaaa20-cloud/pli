/// Conservative defaults for laptops and lower-powered mobile companion hosts.
/// These are policy limits, not measurements of the device's actual RAM or CPU.
#[derive(Debug, Clone)]
pub struct Limits {
    pub max_file_bytes: usize,
    pub max_context_bytes: usize,
    pub max_patch_bytes: usize,
    pub max_files: usize,
    pub max_parallel_tasks: usize,
    pub process_timeout_secs: u64,
    pub max_backups: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_file_bytes: 1_048_576,
            max_context_bytes: 65_536,
            max_patch_bytes: 262_144,
            max_files: 500,
            max_parallel_tasks: 2,
            process_timeout_secs: 30,
            max_backups: 20,
        }
    }
}

impl Limits {
    pub fn low_resource() -> Self {
        Self {
            max_file_bytes: 262_144,
            max_context_bytes: 16_384,
            max_patch_bytes: 65_536,
            max_files: 120,
            max_parallel_tasks: 1,
            process_timeout_secs: 20,
            max_backups: 8,
        }
    }

    pub fn validate(&self) -> bool {
        self.max_file_bytes > 0
            && self.max_context_bytes > 0
            && self.max_patch_bytes > 0
            && self.max_files > 0
            && self.max_parallel_tasks > 0
            && self.process_timeout_secs > 0
    }
}
