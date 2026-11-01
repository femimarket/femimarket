use super::*;
pub async fn command(
    route: fn() -> Router<AppState>,
    care_database: crate::file::FileDbService,
    music_database: crate::file::FileDbService,
    timesheet_database: crate::file::FileDbService,
    rota_database: crate::file::FileDbService,
    log_database: crate::file::FileDbService,
    asset_database: crate::file::FileDbService,
    _ui_database_url: &str,
    _localisation_database_url: &str,
    _user_url: &str,
    web_dir: &std::path::Path,
    media_dir: &std::path::Path,
    _pg_dir: &std::path::Path,
    frpc_dir: &std::path::Path,
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    rota_model: &std::path::Path,
    rota_edit_chars: usize,
) -> Result<(), &'static str> {
    let services = vec![Service {
        host: Some("femi.market".to_string()),
        run: None,
        path: None,
        addr: None,
        color: None,
        strip_prefix: false,
    }];
    let width = services
        .iter()
        .filter_map(|service| service.host.as_deref())
        .map(str::len)
        .max()
        .ok_or("no SERVICE_ variable set")?;
    // Each host's certificate and key, <host>.crt and <host>.key, and its www.'s, sit in the ssl folder of the
    // server's config folder from the directories crate: you copy them there.
    let dirs = directories::ProjectDirs::from("market", "femi", "thebestapps")
        .ok_or("this user has no home folder for the server's config")?;
    let ssl_dir = dirs.config_dir().join("ssl");
    let provider = rustls::crypto::ring::default_provider();
    let mut resolver = rustls::server::ResolvesServerCertUsingSni::new();
    for service in &services {
        let Some(host) = &service.host else {
            continue;
        };
        for served in [host.clone(), format!("www.{host}")] {
            let cert_file = ssl_dir.join(format!("{served}.crt"));
            let key_file = ssl_dir.join(format!("{served}.key"));
            let chain = CertificateDer::pem_file_iter(&cert_file)
                .map_err(|error| {
                    tracing::error!(
                        path = % cert_file.display(), % error, "certificate"
                    );
                    "a certificate file could not be read"
                })?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| {
                    tracing::error!(
                        path = % cert_file.display(), % error, "certificate"
                    );
                    "a certificate file could not be read"
                })?;
            let key = PrivateKeyDer::from_pem_file(&key_file).map_err(|error| {
                tracing::error!(
                    path = % key_file.display(), % error, "certificate key"
                );
                "a certificate key file could not be read"
            })?;
            resolver
                .add(
                    &served,
                    rustls::sign::CertifiedKey::from_der(chain, key, &provider).map_err(
                        |error| {
                            tracing::error!(host = % served, % error, "certificate");
                            "a certificate does not match its key"
                        },
                    )?,
                )
                .map_err(|error| {
                    tracing::error!(host = % served, % error, "certificate");
                    "a certificate could not be added for its host"
                })?;
            tracing::info!("{served} certificate from {}", cert_file.display());
        }
    }
    let childs = services
        .iter()
        .filter_map(|service| match (&service.host, &service.run) {
            (Some(host), Some(run)) => Some((host, run, &service.color)),
            _ => None,
        })
        .map(|(host, run, color)| {
            let colour = match color {
                Some(color) => color.parse::<owo_colors::DynColors>().map_err(|_| {
                    tracing::error!(% host, % color, "colour");
                    "a service's colour is not one owo-colors knows"
                })?,
                None => owo_colors::DynColors::Ansi(
                    [
                        AnsiColors::BrightRed,
                        AnsiColors::BrightGreen,
                        AnsiColors::BrightYellow,
                        AnsiColors::BrightBlue,
                        AnsiColors::BrightMagenta,
                        AnsiColors::BrightCyan,
                    ][host.bytes().map(usize::from).sum::<usize>() % 6],
                ),
            };
            let mut child = tokio::process::Command::new("sh")
                .args(["-c", run])
                .process_group(0)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| {
                    tracing::error!(% host, % error, "spawn");
                    "a service could not be started"
                })?;
            let prefix = format!("{host:width$} |");
            let stdout = child.stdout.take().ok_or_else(|| {
                tracing::error!(% host, "no stdout");
                "a service has no stdout"
            })?;
            let out = prefix.clone();
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", out.color(colour));
                }
            });
            let stderr = child.stderr.take().ok_or_else(|| {
                tracing::error!(% host, "no stderr");
                "a service has no stderr"
            })?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", prefix.color(colour));
                }
            });
            tracing::info!("{host} started `{run}`, pid {:?}", child.id());
            Ok::<_, &'static str>(child)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(provider))
        .with_safe_default_protocol_versions()
        .map_err(|error| {
            tracing::error!(% error, "tls");
            "the TLS protocol versions could not be set"
        })?
        .with_no_client_auth()
        .with_cert_resolver(std::sync::Arc::new(resolver));
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    let tls = axum_server::tls_rustls::RustlsConfig::from_config(std::sync::Arc::new(config));
    let mut frpc = frpc(frpc_dir)?;
    let client = reqwest::Client::new();
    let mut rota_model_bytes = [0u8; 1024];
    let mut unwritten = &mut rota_model_bytes[..];
    std::io::Write::write_fmt(&mut unwritten, format_args!("{}", rota_model.display()))
        .map_err(|_| "ROTA_MODEL is longer than 1024 bytes")?;
    let care_state = AppState {
        database: std::sync::Arc::new(care_database),
        media_dir: media_dir.join("care").to_string_lossy().into_owned(),
        anthropic_url: anthropic_url.to_owned(),
        anthropic_api_key: anthropic_api_key.to_owned(),
        anthropic_model: anthropic_model.to_owned(),
        rota_model: rota_model_bytes,
        rota_edit_chars,
    };
    let music_state = AppState {
        database: std::sync::Arc::new(music_database),
        media_dir: media_dir.join("music").to_string_lossy().into_owned(),
        anthropic_url: anthropic_url.to_owned(),
        anthropic_api_key: anthropic_api_key.to_owned(),
        anthropic_model: anthropic_model.to_owned(),
        rota_model: rota_model_bytes,
        rota_edit_chars,
    };
    let timesheet_state = AppState {
        database: std::sync::Arc::new(timesheet_database),
        media_dir: media_dir.join("timesheet").to_string_lossy().into_owned(),
        anthropic_url: anthropic_url.to_owned(),
        anthropic_api_key: anthropic_api_key.to_owned(),
        anthropic_model: anthropic_model.to_owned(),
        rota_model: rota_model_bytes,
        rota_edit_chars,
    };
    let rota_state = AppState {
        database: std::sync::Arc::new(rota_database),
        media_dir: media_dir.join("rota").to_string_lossy().into_owned(),
        anthropic_url: anthropic_url.to_owned(),
        anthropic_api_key: anthropic_api_key.to_owned(),
        anthropic_model: anthropic_model.to_owned(),
        rota_model: rota_model_bytes,
        rota_edit_chars,
    };
    let log_state = AppState {
        database: std::sync::Arc::new(log_database),
        media_dir: media_dir.join("log").to_string_lossy().into_owned(),
        anthropic_url: anthropic_url.to_owned(),
        anthropic_api_key: anthropic_api_key.to_owned(),
        anthropic_model: anthropic_model.to_owned(),
        rota_model: rota_model_bytes,
        rota_edit_chars,
    };
    let asset_state = AppState {
        database: std::sync::Arc::new(asset_database),
        media_dir: media_dir.join("asset").to_string_lossy().into_owned(),
        anthropic_url: anthropic_url.to_owned(),
        anthropic_api_key: anthropic_api_key.to_owned(),
        anthropic_model: anthropic_model.to_owned(),
        rota_model: rota_model_bytes,
        rota_edit_chars,
    };
    let apps = Router::new()
        .nest("/api/care", route().with_state(care_state.clone()))
        .nest("/api/music", route().with_state(music_state.clone()))
        .nest(
            "/api/timesheet",
            route().with_state(timesheet_state.clone()),
        )
        .nest("/api/log", route().with_state(log_state.clone()))
        .nest("/api/asset", route().with_state(asset_state.clone()))
        .nest("/api/rota", route().with_state(rota_state.clone()));
    let root = Router::new().merge(apps).merge(
        web(
            web_dir,
            media_dir,
            care_state,
            music_state,
            timesheet_state,
            rota_state,
            asset_state,
        )
        .await?,
    );
    let root = services.iter().fold(root, |root, service| {
        let (Some(path), Some(addr)) = (&service.path, &service.addr) else {
            return root;
        };
        let proxy = client.clone();
        let slash = format!("{path}/");
        let target = slash.clone();
        let addr = addr.clone();
        let strip_prefix = service.strip_prefix;
        root.route(
            path,
            get(move || async move { Redirect::temporary(&target) }),
        )
        .nest(
            &slash,
            Router::new().fallback(move |request| {
                forward(proxy.clone(), addr.clone(), strip_prefix, request)
            }),
        )
    });
    let services = std::sync::Arc::new(services);
    let router = Router::new()
        .fallback(move |request: Request| {
            let root = root.clone();
            let client = client.clone();
            let services = services.clone();
            async move {
                let host = match request.uri().authority() {
                    Some(authority) => authority.host().to_string(),
                    None => request
                        .headers()
                        .get(HOST)
                        .ok_or(StatusCode::BAD_REQUEST)?
                        .to_str()
                        .map_err(|_| StatusCode::BAD_REQUEST)?
                        .split(':')
                        .next()
                        .ok_or(StatusCode::BAD_REQUEST)?
                        .to_string(),
                };
                match services.iter().find(|service| {
                    service.host.as_deref() == Some(host.as_str())
                        || service.host.as_deref() == host.strip_prefix("www.")
                }) {
                    Some(Service {
                        addr: Some(addr),
                        path: None,
                        ..
                    }) => forward(client, addr.clone(), false, request).await,
                    _ => {
                        let Ok(response) = root.oneshot(request).await;
                        Ok(response)
                    }
                }
            }
        })
        .layer(axum::middleware::from_fn_with_state(
            log_state,
            log_requests,
        ));
    tokio::spawn(
        axum_server::bind(
            "0.0.0.0:80"
                .parse::<std::net::SocketAddr>()
                .map_err(|_| "0.0.0.0:80 is not an address")?,
        )
        .serve(
            Router::new()
                .fallback(|request: Request| async move {
                    let host = request
                        .headers()
                        .get(HOST)
                        .ok_or(StatusCode::BAD_REQUEST)?
                        .to_str()
                        .map_err(|_| StatusCode::BAD_REQUEST)?;
                    Ok::<_, StatusCode>(Redirect::permanent(&format!(
                        "https://{host}{}",
                        request.uri()
                    )))
                })
                .into_make_service(),
        ),
    );
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .map_err(|error| {
        tracing::error!(% error, "signal");
        "the terminate signal could not be watched"
    })?;
    tokio::select! {
        served = axum_server::bind_rustls("0.0.0.0:443".parse::< std::net::SocketAddr >
        ().map_err(| _ | "0.0.0.0:443 is not an address") ?, tls).serve(router
        .into_make_service_with_connect_info::< std::net::SocketAddr > ()) => served
        .map_err(| error | { tracing::error!(% error, "https");
        "the HTTPS server stopped" }) ?, interrupted = tokio::signal::ctrl_c() =>
        interrupted.map_err(| error | { tracing::error!(% error, "signal");
        "ctrl-c could not be watched" }) ?, _ = terminate.recv() => {}
    }
    tracing::info!("interrupting frpc and every service");
    for pid in [frpc.id()].into_iter().flatten() {
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGINT) };
    }
    for pid in childs.iter().filter_map(|child| child.id()) {
        unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGINT) };
    }
    let stopped = async {
        frpc.wait().await?;
        for mut child in childs {
            child.wait().await?;
        }
        Ok::<_, std::io::Error>(())
    };
    if tokio::time::timeout(std::time::Duration::from_secs(5), stopped)
        .await
        .is_err()
    {
        tracing::warn!("a child is still running after 5 s, killing");
    }
    Ok(())
}
