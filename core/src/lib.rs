//! Laralux core: GUI-independent service orchestration.

pub mod paths;
pub mod bin;
pub mod config;
pub mod service;
pub mod process;
pub mod orchestrator;
pub mod sites;
pub mod site_registry;
pub mod hosts;
pub mod ssl;
pub mod privileged;
pub mod sync;
pub mod setup;
pub mod scaffold;
pub mod php_versions;
pub mod php_static;
pub mod php_cli;
pub mod php_ini;
pub mod terminal;
pub mod filemanager;
pub mod dbgate;
pub mod coredns;
pub mod mkcert_static;
pub mod nginx_static;
pub mod redis_static;
pub mod mariadb_static;
pub mod mailpit_static;
pub mod node_static;
pub mod postgres_static;
pub mod procfile;
pub mod site_procs;
pub mod mongodb_static;
pub mod certutil_static;
pub mod layout;
pub mod orphans;
pub mod tools;
pub mod version_feed;
pub mod progress;
pub mod symlinks;
pub mod autostart;
pub mod logs;

pub use bin::ensure_nginx_bind_cap;
pub use progress::{ProgressEvent, ProgressSink, NullProgress};
pub use layout::{managed_bin_dirs, set_current, installed_versions, apply_versions, probe_version, resolve_installed_version};
pub use config::{Config, LaunchConfig, ServicesConfig};
pub use logs::{clear_all_logs, clear_log, list_logs, trim_oversized, LogError, LogFile, LogsConfig};
pub use autostart::{autostart_path, disable_autostart, enable_autostart, is_autostart_enabled};
pub use tools::{available_versions, install_version, ManagedTool, ToolError, ToolInfo, ToolVersion};
pub use orchestrator::{Orchestrator, ServiceStatus};
pub use paths::LaraluxPaths;
pub use process::RealSpawner;
pub use service::registry::build_services;
pub use service::{ServiceKind, ServiceState};
pub use privileged::{PkexecPrivileged, Privileged, SudoPrivileged};
pub use sites::{
    delete_scanned_site, hide_scanned_site, list_all_sites, scan_sites, valid_scanned_name,
    ProxySpec, Site, SiteFsError, SiteSource,
};
pub use site_registry::{
    validate_domain, ProxyRoute, ProxySite, RegisteredSite, RegistryError, SiteDomains, SiteRegistry,
};
pub use ssl::MkcertIssuer;
pub use sync::{sync_sites, SyncOutcome};
pub use setup::{detect as detect_components, run_setup, Component, ComponentStatus, CurlDownloader, SetupReport};
pub use scaffold::{CommandRunner, RealCommandRunner, SiteTemplate, ScaffoldError, create_site, CreateReport};
pub use php_versions::{php_versions, PhpVersionInfo};
pub use php_static::{install_php_static, PhpStaticError};
pub use php_cli::{ensure_active_php_cli, install_composer, set_active_php};
pub use php_ini::{render_php_ini, validate as validate_php_ini, write_php_ini, PhpIniSettings, PhpIniError};
pub use terminal::{open_terminal, TerminalError};
pub use filemanager::{open_folder, FileManagerError};
pub use dbgate::{ensure_dbgate, open_dbgate, DbgateError};
pub use coredns::{ensure_coredns, corefile, pick_coredns_port, pick_coredns_port_preferring, parse_dropin_port, wait_port_free, coredns_port_free, resolved_dropin, CorednsError, COREDNS_PORT};
pub use mkcert_static::{install_mkcert, MkcertError};
pub use nginx_static::{install_nginx, NginxError};
pub use redis_static::{install_redis, RedisError};
pub use mariadb_static::{install_mariadb, MariadbError};
pub use postgres_static::{install_postgres, install_postgres_version, PostgresError};
pub use procfile::{parse_procfile, read_procfile, ProcEntry};
pub use site_procs::{ProcStatus, SiteProcs};
pub use mongodb_static::{install_mongodb, install_mongodb_version, MongodbError};
pub use node_static::{install_node, NodeError};
pub use certutil_static::{install_certutil, mkcert_install_nss, CertutilError};
pub use orphans::reap as reap_orphans;
pub use symlinks::{link_tool, system_link_path, system_link_paths, unlink_tool, SymlinkError};
