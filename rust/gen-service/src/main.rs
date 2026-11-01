use gen_service::*;
use quote::{format_ident, quote};

#[derive(clap::Parser)]
struct Cli {
    #[arg(long, env = "GEN_CRATE_DIR")]
    crate_dir: String,
    #[arg(long, env = "GEN_DB_FILE")]
    db_file: std::path::PathBuf,
    #[arg(long, env = "GEN_KIND_FILE")]
    kind_file: std::path::PathBuf,
    #[arg(long, env = "GEN_KOTLIN_DIR")]
    kotlin_dir: std::path::PathBuf,
    #[arg(long, env = "GEN_KOTLIN_MODELS_DIR")]
    kotlin_models_dir: std::path::PathBuf,
    #[arg(long)]
    out_dir: String,
}

fn main() -> Result<(), Failure> {
    let cli = <Cli as clap::Parser>::parse();
    let (crate_dir, out, kind_path) = (&cli.crate_dir, &cli.out_dir, &cli.kind_file);
    let conf_dir = cli
        .db_file
        .parent()
        .ok_or(format!("{} has no folder", cli.db_file.display()))?;
    let conf_module = conf_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(format!("{} has no folder name", cli.db_file.display()))?;
    let db_module = cli
        .db_file
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or(format!("{} has no file name", cli.db_file.display()))?;
    let kind_module = kind_path
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or(format!("{} has no file name", kind_path.display()))?;
    let names = (conf_module, db_module, kind_module);
    let db = syn::parse_file(&std::fs::read_to_string(&cli.db_file)?)?;
    let mut records = Vec::new();
    for item in &db.items {
        let syn::Item::Mod(module) = item else {
            continue;
        };
        for item in &module
            .content
            .as_ref()
            .ok_or("a conf module without a body")?
            .1
        {
            let syn::Item::Struct(record) = item else {
                continue;
            };
            if is_record(record) {
                let (module_name, struct_name) =
                    (module.ident.to_string(), record.ident.to_string());
                let dir_name = dir_of(&module_name, &struct_name)?;
                records.push((module_name, struct_name, dir_name));
            }
        }
    }
    let mut traits = Vec::new();
    conf_traits(&db.items, &mut traits);
    let mut kinds = syn::parse_file(&std::fs::read_to_string(&kind_path)?)?;
    let mut missing_kinds = Vec::new();
    for item in &db.items {
        let syn::Item::Mod(module) = item else {
            continue;
        };
        for item in &module
            .content
            .as_ref()
            .ok_or("a conf module without a body")?
            .1
        {
            let syn::Item::Struct(record) = item else {
                continue;
            };
            if !is_record(record) || record.ident.to_string().ends_with("Dto") {
                continue;
            }
            let kind_const = format!("KIND_{}", snake(&record.ident.to_string()).to_uppercase());
            if !kinds.items.iter().any(
                |item| matches!(item, syn::Item::Const(constant) if constant.ident == kind_const),
            ) {
                missing_kinds.push(kind_const);
            }
        }
    }
    if !missing_kinds.is_empty() {
        let mut highest = 0u64;
        let mut found_type = None;
        for item in &kinds.items {
            let syn::Item::Const(constant) = item else {
                continue;
            };
            let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(number),
                ..
            }) = &*constant.expr
            else {
                return Err(
                    format!("{} {} is not a number", kind_path.display(), constant.ident).into(),
                );
            };
            highest = highest.max(number.base10_parse::<u64>()?);
            found_type = Some(constant.ty.clone());
        }
        let kind_type = found_type.ok_or(format!(
            "{} holds no kind to take the type from",
            kind_path.display()
        ))?;
        let mut text = std::fs::read_to_string(&kind_path)?;
        if !text.ends_with('\n') {
            text.push('\n');
        }
        for kind_const in &missing_kinds {
            highest += 1;
            text.push_str(&format!(
                "pub const {kind_const}: {} = {highest};\n",
                quote! { #kind_type }
            ));
            println!(
                "appended {kind_const} = {highest} to {}",
                kind_path.display()
            );
        }
        std::fs::write(&kind_path, &text)?;
        kinds = syn::parse_file(&text)?;
    }
    let (layouts, constants) = layouts(crate_dir, conf_module)?;
    let src = std::fs::canonicalize(conf_dir)?
        .parent()
        .ok_or("conf has no parent directory")?
        .to_path_buf();

    let instrument = |static_message: String| {
        quote! {
            #[tracing::instrument(
                skip_all,
                fields(
                    user = tracing::field::Empty,
                    status = tracing::field::Empty,
                    message = tracing::field::Empty,
                    static_message = #static_message,
                ),
            )]
        }
    };

    std::fs::create_dir_all(&cli.kotlin_dir)?;
    let mut bridge_imports = bridge_part(&cli.kotlin_dir, "UiBridge.imports.part")?;
    let mut bridge_constants = bridge_part(&cli.kotlin_dir, "UiBridge.consts.part")?;
    for item in &db.items {
        let syn::Item::Mod(module) = item else {
            continue;
        };
        let items = &module
            .content
            .as_ref()
            .ok_or("a conf module without a body")?
            .1;
        let module_path = vec![module.ident.to_string()];
        match items
            .iter()
            .any(|item| matches!(item, syn::Item::Struct(record) if is_record(record)))
        {
            true => {
                for item in items {
                    let syn::Item::Mod(child) = item else {
                        continue;
                    };
                    let (_, child_items) = child.content.as_ref().ok_or(format!(
                        "conf mod {}::{} has no body",
                        module.ident, child.ident
                    ))?;
                    write_code(
                        &src,
                        conf_dir,
                        out,
                        &[module_path.clone(), vec![child.ident.to_string()]].concat(),
                        child_items,
                        &records,
                        names,
                    )?;
                }
            }
            false => write_code(&src, conf_dir, out, &module_path, items, &records, names)?,
        }
        if items.is_empty() || !items.iter().all(|item| matches!(item, syn::Item::Const(_))) {
            continue;
        }
        let module_name = module.ident.to_string();
        let constants_path = format!("{conf_module}::{db_module}::{module_name}");
        let mut mirrored = Vec::new();
        for item in items {
            let syn::Item::Const(constant) = item else {
                continue;
            };
            if !matches!(constant.vis, syn::Visibility::Public(_)) {
                continue;
            }
            let Some(const_wire) = wire("", &constant.ty) else {
                println!(
                    "conf {module_name}::{} is not a number, so Kotlin gets no constant for it",
                    constant.ident
                );
                continue;
            };
            let (_, _, value) = constants
                .iter()
                .find(|(path, name, _)| *path == constants_path && constant.ident == name)
                .ok_or(format!(
                    "rust-analyzer has no value for conf {module_name}::{}",
                    constant.ident
                ))?;
            let value = value.as_ref().map_err(|error| {
                format!(
                    "conf {module_name}::{} has no value: {error}",
                    constant.ident
                )
            })?;
            mirrored.push((
                constant.ident.to_string(),
                const_wire,
                *value,
                !is_decimal(&constant.expr),
            ));
        }
        let constants_file = format!("{}.kt", pascal(&module_name));
        let constants_written = cli.kotlin_models_dir.join(&constants_file);
        let constants_state = match constants_written.exists() {
            true => "overwrites the repo file",
            false => "new",
        };
        let (written, labels) = kotlin_constants(
            &kotlin_package(&cli.kotlin_models_dir)?,
            &module_name,
            &mirrored,
        )?;
        bridge_consts(
            &mut bridge_constants,
            &mut bridge_imports,
            &kotlin_package(&cli.kotlin_models_dir)?,
            &module_name.to_uppercase(),
            &mirrored,
        )?;
        std::fs::create_dir_all(&cli.kotlin_models_dir)?;
        std::fs::write(&constants_written, written)?;
        println!(
            "{constants_file} constants, {} constants, {labels} labels, {constants_state}",
            mirrored.len()
        );
    }

    let kotlin_services = kotlin_package(&cli.kotlin_dir)?;
    let kotlin_models = kotlin_package(&cli.kotlin_models_dir)?;
    std::fs::create_dir_all(&cli.kotlin_dir)?;
    let mut bridge_calls = bridge_part(&cli.kotlin_dir, "UiBridge.calls.part")?;
    let mut bridge_refs = bridge_part(&cli.kotlin_dir, "UiBridge.refs.part")?;
    let mut bridge_sizes = bridge_part(&cli.kotlin_dir, "UiBridge.sizes.part")?;
    let mut bridge_names = bridge_part(&cli.kotlin_dir, "UiBridge.names.part")?;
    let mut bridge_ops = bridge_part(&cli.kotlin_dir, "UiBridge.ops.part")?;
    let mut bridge_modules = bridge_part(&cli.kotlin_dir, "UiBridge.modules.part")?;
    for item in &db.items {
        let syn::Item::Mod(module) = item else {
            continue;
        };
        let module_name = module.ident.to_string();
        let items = &module
            .content
            .as_ref()
            .ok_or("a conf module without a body")?
            .1;
        if !items
            .iter()
            .any(|item| matches!(item, syn::Item::Struct(record) if is_record(record)))
        {
            continue;
        }
        let mut service_interface = Vec::new();
        let mut service_class = Vec::new();
        let mut service_imports = Vec::new();
        for item in items {
            let syn::Item::Struct(record) = item else {
                continue;
            };
            let struct_name = record.ident.to_string();
            if !is_record(record) {
                return Err(format!("conf {module_name}::{struct_name} sits among records but is not #[repr(C, align(64))]").into());
            }
            let (_, _, layout) = layouts
                .iter()
                .find(|(layout_module, layout_name, _)| {
                    *layout_module == module_name && *layout_name == struct_name
                })
                .ok_or(format!(
                    "rust-analyzer has no layout for conf {module_name}::{struct_name}"
                ))?;
            let (size, align, field_sizes, const_values) =
                layout.as_ref().map_err(|error| error.clone())?;
            if size != align {
                return Err(format!(
                    "conf {module_name}::{struct_name} is {size} bytes but align({align})"
                )
                .into());
            }
            let filled: u64 = field_sizes
                .iter()
                .map(|(_, field_size, _)| *field_size)
                .sum();
            if filled != *size {
                return Err(format!("conf {module_name}::{struct_name} is {size} bytes but its fields add up to {filled}").into());
            }
            let stored = !struct_name.ends_with("Dto");
            let dir_name = dir_of(&module_name, &struct_name)?;
            let mut wired = Vec::new();
            for field in &record.fields {
                let ident = field
                    .ident
                    .clone()
                    .ok_or(format!("conf {struct_name} has an unnamed field"))?;
                let (_, field_size, field_offset) = field_sizes
                    .iter()
                    .find(|(field_name, _, _)| ident == field_name)
                    .ok_or(format!(
                        "rust-analyzer has no layout for {struct_name}.{ident}"
                    ))?;
                let wire = wire(&ident.to_string(), &field.ty).ok_or(format!(
                    "conf {struct_name}.{ident} has a type with no Kotlin counterpart"
                ))?;
                wired.push((
                    ident.to_string(),
                    wire,
                    matches!(field.vis, syn::Visibility::Public(_)),
                    *field_size,
                    *field_offset,
                ));
            }
            let mut mirrored = Vec::new();
            for item in items {
                let syn::Item::Impl(block) = item else {
                    continue;
                };
                let syn::Type::Path(self_type) = &*block.self_ty else {
                    continue;
                };
                if !self_type.path.is_ident(&record.ident) {
                    continue;
                }
                for impl_item in &block.items {
                    let syn::ImplItem::Const(constant) = impl_item else {
                        continue;
                    };
                    let Some(const_wire) = wire("", &constant.ty) else {
                        println!(
                            "conf {struct_name}::{} is not a number, so Kotlin gets no constant for it",
                            constant.ident
                        );
                        continue;
                    };
                    let (_, value) = const_values
                        .iter()
                        .find(|(name, _)| constant.ident == name)
                        .ok_or(format!(
                            "rust-analyzer has no value for conf {struct_name}::{}",
                            constant.ident
                        ))?;
                    let value = value.as_ref().map_err(|error| {
                        format!(
                            "conf {struct_name}::{} has no value: {error}",
                            constant.ident
                        )
                    })?;
                    mirrored.push((
                        constant.ident.to_string(),
                        const_wire,
                        *value,
                        !is_decimal(&constant.expr),
                    ));
                }
            }
            let struct_ref = ref_name(&struct_name);
            let upper = snake(
                struct_ref
                    .strip_suffix("Ref")
                    .ok_or("a ref name without Ref")?,
            )
            .to_uppercase();
            let (model_top, model_members, model_labels) =
                kotlin_model(&struct_name, &struct_ref, &upper, *size, &wired, &mirrored)?;
            let model_file = format!("{struct_ref}.kt");
            let model_written = cli.kotlin_models_dir.join(&model_file);
            let model_state = match model_written.exists() {
                true => "overwrites the repo file",
                false => "new",
            };
            std::fs::create_dir_all(&cli.kotlin_models_dir)?;
            std::fs::write(
                &model_written,
                kotlin_model_file(
                    &kotlin_models,
                    &struct_ref,
                    &model_top,
                    &model_members,
                    &model_labels,
                ),
            )?;
            println!(
                "{model_file} model, {} constants, {} labels, {model_state}",
                mirrored.len(),
                model_labels.len()
            );
            bridge_ref(
                &mut bridge_refs,
                &mut bridge_sizes,
                &mut bridge_names,
                &mut bridge_imports,
                &kotlin_models,
                &struct_ref,
                &wired,
            )?;
            bridge_consts(
                &mut bridge_constants,
                &mut bridge_imports,
                &kotlin_models,
                &upper,
                &mirrored,
            )?;
            let sent = wired
                .iter()
                .filter(|(name, _, public, _, _)| *public && name != "kind")
                .map(|(name, wire, _, field_size, field_offset)| {
                    (name.clone(), *wire, *field_size, *field_offset)
                })
                .collect::<Vec<_>>();
            let conf_path = vec![module_name.clone()];
            let mut conf_consts = Vec::new();
            let mut conf_uses = Vec::new();
            for item in items {
                match item {
                    syn::Item::Const(constant) => conf_consts.push(syn::parse2::<syn::ItemConst>(
                        crate_paths(quote! { #constant }, &conf_path, &records, names)?,
                    )?),
                    syn::Item::Use(item_use) => conf_uses.push(syn::parse2::<syn::ItemUse>(
                        crate_paths(quote! { #item_use }, &conf_path, &records, names)?,
                    )?),
                    _ => {}
                }
            }
            for (sibling_module, sibling, sibling_dir) in records
                .iter()
                .filter(|(sibling_module, _, _)| *sibling_module == module_name)
            {
                let (sibling_module, sibling, sibling_dir) = (
                    format_ident!("{}", sibling_module),
                    format_ident!("{}", sibling),
                    format_ident!("{}", sibling_dir),
                );
                conf_uses.push(syn::parse2(
                    quote! { use crate::#sibling_module::#sibling_dir::#sibling; },
                )?);
            }
            if !stored {
                let full = format_ident!("{}", struct_name);
                let dir = format_ident!("{}", dir_name);
                let path = format!("/{}", dir_name.replace('_', "-"));
                let repr = record
                    .attrs
                    .iter()
                    .filter(|attr| attr.path().is_ident("repr"));
                let fields = record.fields.iter();
                let mut overrides = Vec::new();
                let mut impl_items = Vec::new();
                for item in items {
                    let syn::Item::Impl(block) = item else {
                        continue;
                    };
                    let syn::Type::Path(self_type) = &*block.self_ty else {
                        continue;
                    };
                    if !self_type.path.is_ident(&record.ident) {
                        continue;
                    }
                    for impl_item in &block.items {
                        match impl_item {
                            syn::ImplItem::Fn(function)
                                if function.sig.ident.to_string().starts_with("endpoint_")
                                    || function.sig.ident.to_string().starts_with("handle_") =>
                            {
                                overrides.push(syn::parse2::<syn::ImplItemFn>(crate_paths(
                                    quote! { #function },
                                    &conf_path,
                                    &records,
                                    names,
                                )?)?)
                            }
                            impl_item => impl_items.push(impl_item.clone()),
                        }
                    }
                }
                for needed in [format!("endpoint_{dir_name}"), format!("handle_{dir_name}")] {
                    if !overrides
                        .iter()
                        .any(|function| function.sig.ident == needed)
                    {
                        return Err(format!(
                            "conf dto {module_name}::{struct_name} has no {needed}"
                        )
                        .into());
                    }
                }
                let own_impl = match impl_items.is_empty() {
                    true => quote! {},
                    false => crate_paths(
                        quote! { impl #full { #(#impl_items)* } },
                        &conf_path,
                        &records,
                        names,
                    )?,
                };
                let module_rs = unparse(quote! {
                    pub mod handle;
                    pub mod route;

                    #(#repr)*
                    #[derive(Debug, Clone, Copy)]
                    pub struct #full {
                        #(#fields),*
                    }

                    #own_impl
                })?;
                let route_rs = unparse_overridden(
                    quote! {
                        use axum::Router;
                        use crate::commands::serve::AppState;

                        pub(crate) fn route() -> Router<AppState> {
                            Router::new().route(#path, axum::routing::post(#dir))
                        }

                        pub(crate) async fn #dir() {}
                    },
                    "endpoint_",
                    &overrides,
                    &conf_uses,
                    &conf_consts,
                    &full,
                    &traits,
                )?;
                let handle_rs = unparse_overridden(
                    quote! {
                        pub(crate) async fn #dir() {}
                    },
                    "handle_",
                    &overrides,
                    &conf_uses,
                    &conf_consts,
                    &full,
                    &traits,
                )?;
                let folder = format!("{out}/{module_name}/{dir_name}");
                std::fs::create_dir_all(&folder)?;
                std::fs::write(format!("{folder}/mod.rs"), module_rs)?;
                std::fs::write(format!("{folder}/route.rs"), route_rs)?;
                std::fs::write(format!("{folder}/handle.rs"), handle_rs)?;
                println!("{module_name}/{dir_name} {size} bytes dto");
                let endpoint = overrides
                    .iter()
                    .find(|function| function.sig.ident == format!("endpoint_{dir_name}"))
                    .ok_or(format!(
                        "conf dto {module_name}::{struct_name} has no endpoint_{dir_name}"
                    ))?;
                let handle = overrides
                    .iter()
                    .find(|function| function.sig.ident == format!("handle_{dir_name}"))
                    .ok_or(format!(
                        "conf dto {module_name}::{struct_name} has no handle_{dir_name}"
                    ))?;
                bridge_dto(
                    &mut bridge_calls,
                    &module_name,
                    &dir_name,
                    &sent,
                    multipart_part(&struct_name, endpoint)?.is_some(),
                )?;
                kotlin_dto(
                    &kotlin_models,
                    &module_name,
                    &dir_name,
                    *size,
                    &sent,
                    &handle_returns(&struct_name, handle, &records)?,
                    multipart_part(&struct_name, endpoint)?.as_deref(),
                    &mut service_interface,
                    &mut service_class,
                    &mut service_imports,
                );
                continue;
            }

            let mut field_names = Vec::new();
            let mut filtered = Vec::new();
            for field in &record.fields {
                let ident = field
                    .ident
                    .clone()
                    .ok_or(format!("conf {struct_name} has an unnamed field"))?;
                field_names.push(ident.to_string());
                if matches!(field.vis, syn::Visibility::Public(_)) && ident != "kind" {
                    filtered.push((ident, field.ty.clone()));
                }
            }

            let full_name = struct_name.clone();
            let var_name = snake(&full_name);
            let kind_const = format!("KIND_{}", var_name.to_uppercase());
            let kind = kinds
                .items
                .iter()
                .find_map(|item| match item {
                    syn::Item::Const(constant) if constant.ident == kind_const => {
                        Some(constant.expr.clone())
                    }
                    _ => None,
                })
                .ok_or(format!("{} has no {kind_const}", kind_path.display()))?;

            let stripped = match dir_name.strip_prefix("list_") {
                Some(rest) => rest.to_string(),
                None => dir_name.clone(),
            };
            let words = stripped.replace('_', " ");
            let many = plural(&words);

            let module = format_ident!("{}", module_name);
            let dir = format_ident!("{}", dir_name);
            let full = format_ident!("{}", full_name);
            let var = format_ident!("{}", var_name);
            let kind_name = format_ident!("{}", kind_const);
            let post_fn = format_ident!("post_{}", dir_name);
            let put_fn = format_ident!("put_{}", dir_name);
            let path = format!("/{}", dir_name.replace('_', "-"));
            let hex_len = proc_macro2::Literal::u64_unsuffixed(size * 2);
            let byte_len = proc_macro2::Literal::u64_unsuffixed(*size);
            let field_size = |name: &str| {
                field_sizes
                    .iter()
                    .find(|(field_name, _, _)| field_name == name)
                    .map(|(_, field_size, _)| *field_size)
                    .ok_or(format!(
                        "rust-analyzer has no size for {struct_name}.{name}"
                    ))
            };
            let id_size = field_size("id")?;
            let filter_mismatch = format!(
                "FILTER_SIZE_MISMATCH: Expected exact {} hex characters",
                size * 2
            );
            let payload_mismatch =
                format!("PAYLOAD_SIZE_MISMATCH: Expected exact {size} byte stride");
            let list_message = format!("only management may list {many}");
            let create_message = format!("only management may create {many}");
            let update_message = format!("only management may update {many}");
            let patch_message = format!("only management may patch {many}");
            let missing = format!("no {words}");
            let article = match words.starts_with(['a', 'e', 'i', 'o', 'u']) {
                true => "an",
                false => "a",
            };
            let list_instrument = instrument(format!("listed {many}"));
            let create_instrument = instrument(format!("created {article} {words}"));
            let update_instrument = instrument(format!("updated {article} {words}"));

            let mut declared = Vec::new();
            let mut impl_items = Vec::new();
            let mut overrides = Vec::new();
            let mut multipart = Vec::new();
            let mut extra = Vec::new();
            for item in items {
                let syn::Item::Impl(block) = item else {
                    continue;
                };
                let syn::Type::Path(self_type) = &*block.self_ty else {
                    continue;
                };
                if !self_type.path.is_ident(&record.ident) {
                    continue;
                }
                for impl_item in &block.items {
                    match impl_item {
                        syn::ImplItem::Fn(function)
                            if function.sig.ident.to_string().starts_with("endpoint_")
                                || function.sig.ident.to_string().starts_with("handle_") =>
                        {
                            if let (Some(handler), Some(part)) = (
                                function.sig.ident.to_string().strip_prefix("endpoint_"),
                                multipart_part(&struct_name, function)?,
                            ) {
                                multipart.push((handler.to_string(), part));
                                for part in extra_parts(function)? {
                                    extra.push((handler.to_string(), part));
                                }
                            }
                            overrides.push(syn::parse2::<syn::ImplItemFn>(crate_paths(
                                quote! { #function },
                                &conf_path,
                                &records,
                                names,
                            )?)?);
                            continue;
                        }
                        syn::ImplItem::Const(constant) => declared.push(constant.ident.to_string()),
                        syn::ImplItem::Fn(function) => {
                            declared.push(function.sig.ident.to_string())
                        }
                        _ => return Err(format!(
                            "conf impl {struct_name} holds an item that is neither a const nor a fn"
                        )
                        .into()),
                    }
                    impl_items.push(crate_paths(
                        quote! { #impl_item },
                        &conf_path,
                        &records,
                        names,
                    )?);
                }
            }
            for function in &overrides {
                if let Some(handler) = function.sig.ident.to_string().strip_prefix("endpoint_") {
                    if !overrides
                        .iter()
                        .any(|other| other.sig.ident == format!("handle_{handler}"))
                    {
                        return Err(format!(
                            "conf impl {struct_name} has endpoint_{handler} but no handle_{handler}"
                        )
                        .into());
                    }
                }
            }
            let declares = |name: &str| declared.iter().any(|declared| declared == name);

            let generated_filter = !declares("passes_filter");
            let text_helpers = generated_filter && filtered.iter().any(|(_, ty)| is_text(ty));
            let text_ops: &[(&str, u8)] = match text_helpers {
                true => &TEXT_OPS,
                false => &[],
            };
            for (name, value) in OPS.iter().chain(text_ops) {
                if !declares(name) {
                    let name = format_ident!("{}", name);
                    impl_items.push(quote! { pub const #name: u8 = #value; });
                }
            }
            for (index, (ident, _)) in filtered.iter().enumerate() {
                let name = format!("FIELD_{}", ident.to_string().to_uppercase());
                if !declares(&name) {
                    let name = format_ident!("{}", name);
                    let index = index as u32;
                    impl_items.push(quote! { pub const #name: u32 = #index; });
                }
            }
            if !declares("passes") {
                impl_items.push(quote! {
                    pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
                        match ((ops >> (3 * field)) & 7) as u8 {
                            Self::OP_NONE => true,
                            Self::OP_EQ => actual == wanted,
                            Self::OP_GT => actual > wanted,
                            Self::OP_GTE => actual >= wanted,
                            Self::OP_LT => actual < wanted,
                            Self::OP_LTE => actual <= wanted,
                            _ => false,
                        }
                    }
                });
            }
            if text_helpers && !declares("passes_text") {
                impl_items.push(quote! {
                    pub fn passes_text<const N: usize>(ops: u64, field: u32, actual: &[u8; N], wanted: &[u8; N]) -> bool {
                        let actual_len = match actual.iter().position(|byte| *byte == 0) {
                            Some(len) => len,
                            None => N,
                        };
                        let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                            Some(len) => len,
                            None => N,
                        };
                        match ((ops >> (3 * field)) & 7) as u8 {
                            Self::OP_NONE => true,
                            Self::OP_EQ => actual == wanted,
                            Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                            Self::OP_CONTAINS => wanted_len == 0 || actual[..actual_len].windows(wanted_len).any(|window| window == &wanted[..wanted_len]),
                            _ => false,
                        }
                    }
                });
            }
            if generated_filter {
                let checks = filtered.iter().map(|(ident, ty)| {
                    let constant = format_ident!("FIELD_{}", ident.to_string().to_uppercase());
                    match is_text(ty) {
                        true => quote! { Self::passes_text(ops, Self::#constant, &self.#ident, &wanted.#ident) },
                        false => quote! { Self::passes(ops, Self::#constant, self.#ident, wanted.#ident) },
                    }
                });
                impl_items.push(quote! {
                    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
                        #(#checks)&&*
                    }
                });
            }

            let repr = record
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("repr"));
            let fields = record.fields.iter();
            let module_rs = unparse(quote! {
                pub mod handle;
                pub mod route;

                #(#repr)*
                #[derive(Debug, Clone, Copy)]
                pub struct #full {
                    #(#fields),*
                }

                impl #full {
                    #(#impl_items)*
                }

                pub const #kind_name: u8 = #kind;
            })?;

            let patched = filtered
                .iter()
                .filter(|(ident, _)| ident != "id")
                .collect::<Vec<_>>();
            let patch_fns = patched
                .iter()
                .map(|(ident, _)| format_ident!("patch_{}_{}", dir_name, ident))
                .collect::<Vec<_>>();
            let patch_paths = patched
                .iter()
                .map(|(ident, _)| format!("{path}/{}", ident.to_string().replace('_', "-")))
                .collect::<Vec<_>>();
            let patch_names = patched.iter().map(|(ident, _)| ident).collect::<Vec<_>>();
            let patch_types = patched.iter().map(|(_, ty)| ty).collect::<Vec<_>>();
            let patch_instruments = patched
                .iter()
                .map(|(ident, _)| {
                    instrument(format!(
                        "changed the {} of {article} {words}",
                        ident.to_string().replace('_', " ")
                    ))
                })
                .collect::<Vec<_>>();
            let patch_mismatches = patched
                .iter()
                .map(|(ident, _)| {
                    Ok(format!(
                        "PAYLOAD_SIZE_MISMATCH: Expected exact {} byte stride",
                        id_size + field_size(&ident.to_string())?
                    ))
                })
                .collect::<Result<Vec<_>, String>>()?;

            let route_rs = unparse_overridden(
                quote! {
                    use axum::body::Bytes;
                    use axum::extract::State;
                    use axum::http::{HeaderMap, StatusCode};
                    use axum::Router;
                    use axum_extra::headers::authorization::Bearer;
                    use axum_extra::headers::Authorization;
                    use axum_extra::TypedHeader;
                    use crate::commands::serve::AppState;
                    use crate::#module::#dir::#full;

                    pub(crate) fn route() -> Router<AppState> {
                        Router::new()
                            .route(#path, axum::routing::get(#dir).post(#post_fn).put(#put_fn))
                            #(.route(#patch_paths, axum::routing::patch(#patch_fns)))*
                    }

                    #list_instrument
                    pub(crate) async fn #dir(
                        State(state): State<AppState>,
                        TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
                        headers: HeaderMap,
                    ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
                        let span = tracing::Span::current();
                        let mut wanted: #full = unsafe { std::mem::zeroed() };
                        if let Some(filter) = headers.get("filter") {
                            if filter.len() != #hex_len {
                                span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", #filter_mismatch, filter.len())));
                                return Err((StatusCode::BAD_REQUEST, #filter_mismatch));
                            }
                            hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut #full as *mut u8, #byte_len) }).map_err(|error| {
                                span.record("status", 400).record("message", tracing::field::display(&error));
                                (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                            })?;
                        }
                        let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const #full as *const u8).add(8) as *const u64) };
                        state.require(bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, #list_message).await?;
                        let mut found: [std::mem::MaybeUninit<#full>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                        let count = super::handle::#dir(state.database.as_ref(), &wanted, ops, &mut found)
                            .await
                            .map_err(|error| {
                                span.record("status", 500).record("message", error);
                                (StatusCode::INTERNAL_SERVER_ERROR, error)
                            })?;
                        span.record("status", 200);
                        let bytes = unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<#full>()) };
                        Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
                    }

                    #create_instrument
                    pub(crate) async fn #post_fn(
                        State(state): State<AppState>,
                        TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
                        body: Bytes,
                    ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
                        let span = tracing::Span::current();
                        let expected_stride = std::mem::size_of::<#full>();
                        if body.len() != expected_stride {
                            span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", #payload_mismatch, body.len())));
                            return Err((StatusCode::BAD_REQUEST, #payload_mismatch));
                        }
                        state.require(bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, #create_message).await?;
                        let #var = super::handle::#post_fn(state.database.as_ref(), unsafe { std::ptr::read_unaligned(body.as_ptr() as *const #full) })
                            .await
                            .map_err(|error| {
                                span.record("status", 500).record("message", error);
                                (StatusCode::INTERNAL_SERVER_ERROR, error)
                            })?;
                        span.record("status", 200);
                        let bytes = unsafe { std::slice::from_raw_parts(&#var as *const #full as *const u8, std::mem::size_of::<#full>()) };
                        Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
                    }

                    #update_instrument
                    pub(crate) async fn #put_fn(
                        State(state): State<AppState>,
                        TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
                        body: Bytes,
                    ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
                        let span = tracing::Span::current();
                        let expected_stride = std::mem::size_of::<#full>();
                        if body.len() != expected_stride {
                            span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", #payload_mismatch, body.len())));
                            return Err((StatusCode::BAD_REQUEST, #payload_mismatch));
                        }
                        let #var: #full = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const #full) };
                        state.require(bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, #update_message).await?;
                        super::handle::#put_fn(state.database.as_ref(), #var)
                            .await
                            .map_err(|error| {
                                span.record("status", 500).record("message", error);
                                (StatusCode::INTERNAL_SERVER_ERROR, error)
                            })?
                            .ok_or_else(|| {
                                span.record("status", 404).record("message", tracing::field::display(&#var.id));
                                (StatusCode::NOT_FOUND, #missing)
                            })?;
                        span.record("status", 200);
                        Ok(axum::response::Response::new(axum::body::Body::empty()))
                    }

                    #(
                        #patch_instruments
                        pub(crate) async fn #patch_fns(
                            State(state): State<AppState>,
                            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
                            body: Bytes,
                        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
                            let span = tracing::Span::current();
                            let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<#patch_types>();
                            if body.len() != expected_stride {
                                span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", #patch_mismatches, body.len())));
                                return Err((StatusCode::BAD_REQUEST, #patch_mismatches));
                            }
                            let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
                            let #patch_names: #patch_types = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const #patch_types) };
                            state.require(bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, #patch_message).await?;
                            super::handle::#patch_fns(state.database.as_ref(), id, #patch_names)
                                .await
                                .map_err(|error| {
                                    span.record("status", 500).record("message", error);
                                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                                })?
                                .ok_or_else(|| {
                                    span.record("status", 404).record("message", tracing::field::display(&id));
                                    (StatusCode::NOT_FOUND, #missing)
                                })?;
                            span.record("status", 200);
                            Ok(axum::response::Response::new(axum::body::Body::empty()))
                        }
                    )*
                },
                "endpoint_",
                &overrides,
                &conf_uses,
                &conf_consts,
                &full,
                &traits,
            )?;

            let list_output = match declares(&dir_name) {
                true => {
                    quote! { found[..count].iter_mut().for_each(|#var| unsafe { #var.assume_init_mut() }.#dir()); }
                }
                false => quote! {},
            };
            let post_output = match declares(&format!("post_{dir_name}")) {
                true => quote! { #var.#post_fn(); },
                false => quote! {},
            };
            let put_input = match declares(&format!("put_{dir_name}")) {
                true => quote! { #var.#put_fn(); },
                false => quote! {},
            };
            let patch_inputs = patch_fns
                .iter()
                .map(|patch_fn| match declares(&patch_fn.to_string()) {
                    true => quote! { #var.#patch_fn(); },
                    false => quote! {},
                })
                .collect::<Vec<_>>();
            let get_fn = format_ident!("get_{}", dir_name);
            let get_handle = match declares(&get_fn.to_string()) {
                true => quote! {
                    pub(crate) async fn #get_fn(db_service: &impl DbService, id: u64) -> Result<Option<#full>, &'static str> {
                        match db_service.id::<#full>(id).await? {
                            Some(mut #var) => {
                                #var.#get_fn();
                                Ok(Some(#var))
                            }
                            None => Ok(None),
                        }
                    }
                },
                false => quote! {},
            };
            let handle_rs = unparse_overridden(
                quote! {
                    use crate::db_service::DbService;
                    use crate::id_service::IdService;
                    use crate::#module::#dir::{#full, #kind_name};

                    pub(crate) async fn #dir(db_service: &impl DbService, wanted: &#full, ops: u64, found: &mut [std::mem::MaybeUninit<#full>; 1000]) -> Result<usize, &'static str> {
                        let count = db_service
                            .filter1000(
                                #kind_name,
                                |#var: &#full| {
                                    #var.passes_filter(wanted, ops)
                                },
                                found,
                            )
                            .await
                            ?;
                        #list_output
                        Ok(count)
                    }

                    #get_handle

                    pub(crate) async fn #post_fn(db_service: &(impl DbService + IdService), body: #full) -> Result<#full, &'static str> {
                        let next_id = db_service.next_id().await;
                        let mut #var = body;
                        #var.id = next_id.id();
                        #var.kind = u16::from(#kind_name);
                        db_service.create_with_id(unsafe { std::slice::from_raw_parts((&#var as *const #full) as *const u8, std::mem::size_of::<#full>()) }).await?;
                        next_id.commit();
                        #post_output
                        Ok(#var)
                    }

                    pub(crate) async fn #put_fn(db_service: &impl DbService, body: #full) -> Result<Option<()>, &'static str> {
                        match db_service.id::<#full>(body.id).await? {
                            Some(_) => {
                                let mut #var = body;
                                #var.kind = u16::from(#kind_name);
                                #put_input
                                db_service.update_with_id(#var.id, unsafe { std::slice::from_raw_parts((&#var as *const #full) as *const u8, std::mem::size_of::<#full>()) }).await?;
                                Ok(Some(()))
                            }
                            None => Ok(None),
                        }
                    }

                    #(
                        pub(crate) async fn #patch_fns(db_service: &impl DbService, id: u64, #patch_names: #patch_types) -> Result<Option<()>, &'static str> {
                            match db_service.id::<#full>(id).await? {
                                Some(mut #var) => {
                                    #var.#patch_names = #patch_names;
                                    #patch_inputs
                                    db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&#var as *const #full) as *const u8, std::mem::size_of::<#full>()) }).await?;
                                    Ok(Some(()))
                                }
                                None => Ok(None),
                            }
                        }
                    )*
                },
                "handle_",
                &overrides,
                &conf_uses,
                &conf_consts,
                &full,
                &traits,
            )?;

            let folder = format!("{out}/{module_name}/{dir_name}");
            std::fs::create_dir_all(&folder)?;
            std::fs::write(format!("{folder}/mod.rs"), module_rs)?;
            std::fs::write(format!("{folder}/route.rs"), route_rs)?;
            std::fs::write(format!("{folder}/handle.rs"), handle_rs)?;
            println!("{module_name}/{dir_name} {size} bytes");

            let (_, _, _, _, ops_offset) = wired
                .iter()
                .find(|(name, _, _, _, _)| name == "kind")
                .ok_or(format!("conf {struct_name} has no kind"))?;
            let ops = kotlin_ops(&struct_name, &sent, &mirrored)?;
            bridge_record(
                &mut bridge_calls,
                &mut bridge_ops,
                &module_name,
                &dir_name,
                &sent,
                &ops,
                &multipart,
                &extra,
            )?;
            kotlin_record(
                &kotlin_models,
                &module_name,
                &dir_name,
                &struct_ref,
                *size,
                &sent,
                &ops,
                id_size,
                *ops_offset,
                &multipart,
                &extra,
                &mut service_interface,
                &mut service_class,
                &mut service_imports,
            );
        }
        let mut declarations = Vec::new();
        for (_, _, dir_name) in records
            .iter()
            .filter(|(record_module, _, _)| *record_module == module_name)
        {
            let dir = format_ident!("{}", dir_name);
            declarations.push(syn::parse2::<syn::Item>(quote! { pub mod #dir; })?);
        }
        for item in items {
            let syn::Item::Mod(syn::ItemMod {
                attrs, vis, ident, ..
            }) = item
            else {
                continue;
            };
            declarations.push(syn::parse2::<syn::Item>(
                quote! { #(#attrs)* #vis mod #ident; },
            )?);
        }
        write_entity_mod(&src, out, &module_name, &declarations)?;

        let service_file = format!("{}Service.kt", pascal(&module_name));
        let service_written = cli.kotlin_dir.join(&service_file);
        let service_state = match service_written.exists() {
            true => "overwrites the repo file",
            false => "new",
        };
        std::fs::create_dir_all(&cli.kotlin_dir)?;
        std::fs::write(
            &service_written,
            kotlin_service(
                &kotlin_services,
                &module_name,
                &service_interface,
                &service_class,
                &service_imports,
            )?,
        )?;
        println!(
            "{service_file} service, {} methods, {service_state}",
            service_interface
                .iter()
                .filter(|(key, _)| key.starts_with("fun "))
                .count()
        );
        std::io::Write::write_fmt(&mut bridge_modules, format_args!("{module_name}\n"))?;
    }
    drop(bridge_calls);
    drop(bridge_refs);
    drop(bridge_sizes);
    drop(bridge_names);
    drop(bridge_imports);
    drop(bridge_ops);
    drop(bridge_modules);
    drop(bridge_constants);
    bridge_close(&cli.kotlin_dir, &kotlin_services)?;
    println!("UiBridge.kt bridge, every service call, ref field and op by name");
    Ok(())
}
