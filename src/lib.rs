
use plugin_toolkit::service::{Runtime, ServiceBackend, ServiceCapability};

#[derive(Debug, Clone)]
pub struct KapowarrServiceBackend {
    provider: &'static str,
}

impl KapowarrServiceBackend {
    pub fn new(provider: &'static str) -> Self {
        Self { provider }
    }
}

impl ServiceBackend for KapowarrServiceBackend {
    fn provider(&self) -> &str {
        self.provider
    }

    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc, Runtime::Vm]
    }

    fn capabilities(&self) -> Vec<ServiceCapability> {
        vec![
            ServiceCapability::Deploy,
            ServiceCapability::Backup,
            ServiceCapability::Restore,
            ServiceCapability::Configure,
            ServiceCapability::Status,
        ]
    }

    fn default_port(&self) -> u16 {
        5656
    }

    fn data_paths(&self) -> Vec<String> {
        vec!["/app/db".to_string()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_backend_declares_config_only() {
        let k = KapowarrServiceBackend::new("kapowarr");
        assert_eq!(k.provider(), "kapowarr");
        assert_eq!(k.default_port(), 5656);
        assert_eq!(k.data_paths(), vec!["/app/db".to_string()]);
    }
}
