plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("kapowarr", plugin_toolkit::plugin_version!())
        .service(kapowarr::KapowarrServiceBackend::new("kapowarr"))
        .serve()
}
