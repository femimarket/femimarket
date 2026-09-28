use super::*;
pub async fn command(
    database: crate::file::FileDbService,
    motis_url: &str,
    ui_database_url: &str,
    localisation_database_url: &str,
    geo_database_url: &str,
    user_url: &str,
    web_dir: &std::path::Path,
    media_dir: &std::path::Path,
    wp_dir: &std::path::Path,
    php_fpm: &str,
    pg_dir: &std::path::Path,
    frpc_dir: &std::path::Path,
    weight_solver_max_seconds: i32,
    weight_solver_workers: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    let services = vec![
        Service { host : Some("springcarerecruitment.com".to_string()), run :
        Some("cd $HOME/htmlapps/springcarerecruitment.com && npm start".to_string()),
        path : None, addr : Some("http://localhost:9001".to_string()), ssldir :
        Some(std::path::PathBuf::from("/Users/u/sslapps/femi/")), color :
        Some("bright magenta".to_string()), strip_prefix : false, }, Service { host :
        Some("femi.market".to_string()), run : None, path : None, addr : None, ssldir :
        Some(std::path::PathBuf::from("/Users/u/sslapps/femi/")), color : None,
        strip_prefix : false, }, Service { host : Some("timesheet".to_string()), run :
        Some(r#"cd $HOME/jsapps/timesheet && (grep -q trailingSlash next.config.mjs || ((grep -q basePath next.config.mjs || sed -i "" "s|const nextConfig = {|const nextConfig = { basePath: \"/timesheet\",|" next.config.mjs) && sed -i "" "s|basePath: \"/timesheet\",|basePath: \"/timesheet\", trailingSlash: true,|" next.config.mjs && npm run build)) && npm start -- --port 9008 -H 0.0.0.0"#
        .to_string()), path : Some("/timesheet".to_string()), addr :
        Some("http://localhost:9008".to_string()), ssldir : None, color : None,
        strip_prefix : false, },
    ];
    let width = services
        .iter()
        .filter_map(|service| service.host.as_deref())
        .map(str::len)
        .max()
        .ok_or("no SERVICE_ variable set")?;
    let provider = rustls::crypto::ring::default_provider();
    let mut resolver = rustls::server::ResolvesServerCertUsingSni::new();
    for service in &services {
        let (Some(host), Some(dir)) = (&service.host, &service.ssldir) else { continue };
        for served in [host.clone(), format!("www.{host}")] {
            let cert_file = dir.join(format!("{served}.crt"));
            let key_file = dir.join(format!("{served}.key"));
            let chain = CertificateDer::pem_file_iter(&cert_file)
                .map_err(|error| format!("{}: {error}", cert_file.display()))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("{}: {error}", cert_file.display()))?;
            let key = PrivateKeyDer::from_pem_file(&key_file)
                .map_err(|error| format!("{}: {error}", key_file.display()))?;
            resolver
                .add(
                    &served,
                    rustls::sign::CertifiedKey::from_der(chain, key, &provider)?,
                )
                .map_err(|error| format!("{served}: {error}"))?;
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
                Some(color) => {
                    color
                        .parse::<owo_colors::DynColors>()
                        .map_err(|_| {
                            format!(
                                "{host}: color `{color}` is not one owo-colors knows"
                            )
                        })?
                }
                None => {
                    owo_colors::DynColors::Ansi(
                        [
                            AnsiColors::BrightRed,
                            AnsiColors::BrightGreen,
                            AnsiColors::BrightYellow,
                            AnsiColors::BrightBlue,
                            AnsiColors::BrightMagenta,
                            AnsiColors::BrightCyan,
                        ][host.bytes().map(usize::from).sum::<usize>() % 6],
                    )
                }
            };
            let mut child = tokio::process::Command::new("sh")
                .args(["-c", run])
                .process_group(0)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| format!("{host}: {error}"))?;
            let prefix = format!("{host:width$} |");
            let stdout = child.stdout.take().ok_or(format!("{host}: no stdout"))?;
            let out = prefix.clone();
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", out.color(colour));
                }
            });
            let stderr = child.stderr.take().ok_or(format!("{host}: no stderr"))?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", prefix.color(colour));
                }
            });
            tracing::info!("{host} started `{run}`, pid {:?}", child.id());
            Ok::<_, Box<dyn std::error::Error>>(child)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut config = rustls::ServerConfig::builder_with_provider(
            std::sync::Arc::new(provider),
        )
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_cert_resolver(std::sync::Arc::new(resolver));
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    let tls = axum_server::tls_rustls::RustlsConfig::from_config(
        std::sync::Arc::new(config),
    );
    let mut phpfm = phpfm(wp_dir)?;
    let mut frpc = frpc(frpc_dir)?;
    let client = reqwest::Client::new();
    let apps = Router::new()
        .nest(
            "/api/care",
            Router::new()
                .merge(crate::care::list_doc::route::route())
                .merge(crate::care::list_shift::route::route())
                .merge(crate::care::list_holiday::route::route())
                .merge(crate::care::list_nearby_shift::route::route())
                .merge(crate::care::list_rota::route::route())
                .merge(crate::care::list_slot::route::route())
                .merge(crate::care::list_weight::route::route())
                .merge(crate::care::list_whitelist::route::route())
                .merge(crate::care::solve_rota::route::route()),
        )
        .nest("/api/user", Router::new().merge(crate::user::route::route()))
        .nest("/api/chat", Router::new().merge(crate::chat::route::route()))
        .nest(
            "/api/travel",
            Router::new().merge(crate::travel::compute_journey::route::route()),
        )
        .nest("/api/geo", Router::new().merge(crate::geo::route::route()))
        .nest(
            "/api/music",
            Router::new()
                .merge(crate::music::upload_song::route::route())
                .merge(crate::music::upload_image::route::route())
                .merge(crate::music::extract_genre::route::route())
                .merge(crate::music::extract_image::route::route())
                .merge(crate::music::extract_lyrics::route::route())
                .merge(crate::music::list_asset::route::route())
                .merge(crate::music::list_asset_link::route::route())
                .merge(crate::music::list_line::route::route())
                .merge(crate::music::list_lyrics::route::route()),
        )
        .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
        .layer(axum::middleware::from_fn(log_requests))
        .with_state(crate::commands::serve::AppState {
            database: std::sync::Arc::new(database),
            geo_database_url: geo_database_url.to_string(),
            motis_url: motis_url.to_string(),
            fs_url: media_dir.to_string_lossy().into_owned(),
            weight_solver_max_seconds,
            weight_solver_workers,
        });
    let root = Router::new()
        .merge(apps)
        .route("/blog", get(|| async { Redirect::temporary("/blog/") }))
        .nest(
            "/blog/",
            wordpress_service::commands::serve::start_server(wp_dir, php_fpm).await?,
        )
        .merge(web(web_dir, media_dir).await?);
    let root = services
        .iter()
        .fold(
            root,
            |root, service| {
                let (Some(path), Some(addr)) = (&service.path, &service.addr) else {
                    return root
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
                        Router::new()
                            .fallback(move |request| forward(
                                proxy.clone(),
                                addr.clone(),
                                strip_prefix,
                                request,
                            )),
                    )
            },
        );
    let services = std::sync::Arc::new(services);
    let router = Router::new()
        .fallback(move |request: Request| {
            let root = root.clone();
            let client = client.clone();
            let services = services.clone();
            async move {
                let host = match request.uri().authority() {
                    Some(authority) => authority.host().to_string(),
                    None => {
                        request
                            .headers()
                            .get(HOST)
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_str()
                            .map_err(|_| StatusCode::BAD_REQUEST)?
                            .split(':')
                            .next()
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_string()
                    }
                };
                match services
                    .iter()
                    .find(|service| {
                        service.host.as_deref() == Some(host.as_str())
                            || service.host.as_deref() == host.strip_prefix("www.")
                    })
                {
                    Some(Service { addr: Some(addr), path: None, .. }) => {
                        forward(client, addr.clone(), false, request).await
                    }
                    _ => {
                        let Ok(response) = root.oneshot(request).await;
                        Ok(response)
                    }
                }
            }
        });
    tokio::spawn(
        axum_server::bind("0.0.0.0:80".parse::<std::net::SocketAddr>()?)
            .serve(
                Router::new()
                    .fallback(|request: Request| async move {
                        let host = request
                            .headers()
                            .get(HOST)
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_str()
                            .map_err(|_| StatusCode::BAD_REQUEST)?;
                        Ok::<
                            _,
                            StatusCode,
                        >(
                            Redirect::permanent(
                                &format!("https://{host}{}", request.uri()),
                            ),
                        )
                    })
                    .into_make_service(),
            ),
    );
    let mut terminate = tokio::signal::unix::signal(
        tokio::signal::unix::SignalKind::terminate(),
    )?;
    tokio::select! {
        served = axum_server::bind_rustls("0.0.0.0:443".parse::< std::net::SocketAddr >
        () ?, tls).serve(router.into_make_service_with_connect_info::<
        std::net::SocketAddr > ()) => served ?, interrupted = tokio::signal::ctrl_c() =>
        interrupted ?, _ = terminate.recv() => {}
    }
    tracing::info!("interrupting php-fpm, frpc and every service");
    for pid in [phpfm.id(), frpc.id()].into_iter().flatten() {
        unsafe { libc::kill(pid as libc::pid_t, libc::SIGINT) };
    }
    for pid in childs.iter().filter_map(|child| child.id()) {
        unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGINT) };
    }
    let stopped = async {
        phpfm.wait().await?;
        frpc.wait().await?;
        for mut child in childs {
            child.wait().await?;
        }
        Ok::<_, std::io::Error>(())
    };
    if tokio::time::timeout(std::time::Duration::from_secs(5), stopped).await.is_err() {
        tracing::warn!("a child is still running after 5 s, killing");
    }
    Ok(())
}
