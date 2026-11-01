use quote::{format_ident, quote};
use ra_ap_hir as hir;
use std::io::Write as _;

pub type Failure = Box<dyn std::error::Error>;

pub const OPS: [(&str, u8); 6] = [
    ("OP_NONE", 0),
    ("OP_EQ", 1),
    ("OP_GT", 2),
    ("OP_GTE", 3),
    ("OP_LT", 4),
    ("OP_LTE", 5),
];

pub const TEXT_OPS: [(&str, u8); 2] = [("OP_STARTS_WITH", 6), ("OP_CONTAINS", 7)];

pub type Layout = Result<
    (
        u64,
        u64,
        Vec<(String, u64, u64)>,
        Vec<(String, Result<i128, String>)>,
    ),
    String,
>;

pub type Constants = Vec<(String, String, Result<i128, String>)>;

pub fn layouts(
    crate_dir: &str,
    conf_module: &str,
) -> Result<(Vec<(String, String, Layout)>, Constants), Failure> {
    let load_config = ra_ap_load_cargo::LoadCargoConfig {
        load_out_dirs_from_check: false,
        with_proc_macro_server: ra_ap_load_cargo::ProcMacroServerChoice::None,
        prefill_caches: false,
        num_worker_threads: 1,
        proc_macro_processes: 0,
    };
    let (db, _vfs, _proc_macro) = ra_ap_load_cargo::load_workspace_at(
        std::path::Path::new(crate_dir),
        &ra_ap_project_model::CargoConfig::default(),
        &load_config,
        &|progress| println!("{progress}"),
    )?;
    hir::attach_db(&db, || {
        let conf = hir::Crate::all(&db)
            .into_iter()
            .filter(|krate| krate.origin(&db).is_local())
            .flat_map(|krate| krate.root_module(&db).children(&db))
            .find(|module| {
                module
                    .name(&db)
                    .is_some_and(|name| name.as_str() == conf_module)
            })
            .ok_or(format!(
                "no crate in {crate_dir} declares a {conf_module} module"
            ))?;
        let mut out = Vec::new();
        let mut constants = Vec::new();
        let mut modules = vec![conf];
        let evaluated = |constant: hir::Const| {
            constant
                .eval(&db)
                .map_err(|error| format!("{error:?}"))
                .and_then(|evaluated| {
                    evaluated
                        .render_debug(&db)
                        .map_err(|error| format!("{error:?}"))
                })
                .and_then(|rendered| match rendered.split(' ').next() {
                    Some(number) => number
                        .parse::<i128>()
                        .map_err(|_| format!("{rendered} is not a whole number")),
                    None => Err(format!("{rendered} is not a whole number")),
                })
        };
        while let Some(module) = modules.pop() {
            let mut module_consts = Vec::new();
            for implementation in module.impl_defs(&db) {
                let Some(owner) = implementation.self_ty(&db).as_adt() else {
                    continue;
                };
                for item in implementation.items(&db) {
                    let hir::AssocItem::Const(constant) = item else {
                        continue;
                    };
                    let Some(name) = constant.name(&db) else {
                        continue;
                    };
                    module_consts.push((
                        owner.name(&db).as_str().to_string(),
                        name.as_str().to_string(),
                        evaluated(constant),
                    ));
                }
            }
            let module_path = module
                .path_to_root(&db)
                .into_iter()
                .rev()
                .filter_map(|module| module.name(&db))
                .map(|name| name.as_str().to_string())
                .collect::<Vec<_>>()
                .join("::");
            for def in module.declarations(&db) {
                if let hir::ModuleDef::Const(constant) = def {
                    if let Some(name) = constant.name(&db) {
                        constants.push((
                            module_path.clone(),
                            name.as_str().to_string(),
                            evaluated(constant),
                        ));
                    }
                }
                let hir::ModuleDef::Adt(hir::Adt::Struct(record)) = def else {
                    continue;
                };
                let module_name = match module.name(&db) {
                    Some(name) => name.as_str().to_string(),
                    None => String::new(),
                };
                let measured = hir::Adt::Struct(record)
                    .layout(&db)
                    .map_err(|error| {
                        format!("{} has no layout: {error:?}", record.name(&db).as_str())
                    })
                    .and_then(|layout| {
                        let mut field_sizes = Vec::new();
                        for field in record.fields(&db) {
                            let field_layout = field.layout(&db).map_err(|error| {
                                format!(
                                    "{}.{} has no layout: {error:?}",
                                    record.name(&db).as_str(),
                                    field.name(&db).as_str()
                                )
                            })?;
                            let field_offset = layout.field_offset(field).ok_or(format!(
                                "{}.{} has no offset",
                                record.name(&db).as_str(),
                                field.name(&db).as_str()
                            ))?;
                            field_sizes.push((
                                field.name(&db).as_str().to_string(),
                                field_layout.size(),
                                field_offset,
                            ));
                        }
                        let consts = module_consts
                            .iter()
                            .filter(|(owner, _, _)| owner == record.name(&db).as_str())
                            .map(|(_, name, value)| (name.clone(), value.clone()))
                            .collect::<Vec<_>>();
                        Ok((layout.size(), layout.align(), field_sizes, consts))
                    });
                out.push((module_name, record.name(&db).as_str().to_string(), measured));
            }
            modules.extend(module.children(&db));
        }
        Ok((out, constants))
    })
}

pub fn snake(pascal: &str) -> String {
    let mut out = String::new();
    for (index, character) in pascal.chars().enumerate() {
        if character.is_uppercase() && index > 0 {
            out.push('_');
        }
        out.push(character.to_ascii_lowercase());
    }
    out
}

pub fn pascal(snake: &str) -> String {
    snake
        .split('_')
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

pub fn camel(snake: &str) -> String {
    let pascal_name = pascal(snake);
    let mut characters = pascal_name.chars();
    match characters.next() {
        Some(first) => first.to_ascii_lowercase().to_string() + characters.as_str(),
        None => String::new(),
    }
}

pub fn kotlin_package(dir: &std::path::Path) -> Result<String, Failure> {
    let components = dir
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>();
    let root = components
        .iter()
        .rposition(|component| component == "kotlin")
        .ok_or(format!(
            "{} is not under a kotlin source root",
            dir.display()
        ))?;
    Ok(components[root + 1..].join("."))
}

pub fn plural(words: &str) -> String {
    if words.ends_with("ss")
        || words.ends_with("sh")
        || words.ends_with("ch")
        || words.ends_with('x')
    {
        format!("{words}es")
    } else if words.ends_with('s') {
        words.to_string()
    } else if words.ends_with('y')
        && !words.ends_with("ay")
        && !words.ends_with("ey")
        && !words.ends_with("oy")
        && !words.ends_with("uy")
    {
        format!("{}ies", &words[..words.len() - 1])
    } else {
        format!("{words}s")
    }
}

pub fn is_text(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Array(array) => {
            matches!(&*array.elem, syn::Type::Path(path) if path.path.is_ident("u8"))
        }
        _ => false,
    }
}

pub fn is_record(record: &syn::ItemStruct) -> bool {
    record
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("repr") && has_ident(quote! { #attr }, "align"))
}

pub fn included_files(
    tokens: proc_macro2::TokenStream,
    out: &mut Vec<String>,
) -> Result<(), Failure> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    for (index, tree) in trees.iter().enumerate() {
        match (tree, trees.get(index + 1), trees.get(index + 2)) {
            (
                proc_macro2::TokenTree::Ident(name),
                Some(proc_macro2::TokenTree::Punct(bang)),
                Some(proc_macro2::TokenTree::Group(group)),
            ) if (name == "include_str" || name == "include_bytes") && bang.as_char() == '!' => {
                out.push(syn::parse2::<syn::LitStr>(group.stream())?.value());
            }
            (proc_macro2::TokenTree::Group(group), ..) => included_files(group.stream(), out)?,
            _ => {}
        }
    }
    Ok(())
}

pub fn write_code(
    src: &std::path::Path,
    conf_dir: &std::path::Path,
    out: &str,
    path: &[String],
    items: &[syn::Item],
    records: &[(String, String, String)],
    names: (&str, &str, &str),
) -> Result<(), Failure> {
    let relative = path.join("/");
    let mut files = Vec::new();
    let mut file_items = Vec::new();
    for item in items {
        match item {
            syn::Item::Mod(syn::ItemMod {
                attrs,
                vis,
                ident,
                content: Some((_, child_items)),
                ..
            }) => {
                let mut child_path = path.to_vec();
                child_path.push(ident.to_string());
                write_code(src, conf_dir, out, &child_path, child_items, records, names)?;
                file_items.push(syn::parse2::<syn::Item>(
                    quote! { #(#attrs)* #vis mod #ident; },
                )?);
            }
            syn::Item::Fn(function) => {
                let ident = &function.sig.ident;
                let vis = &function.vis;
                let mut moved = function.clone();
                if matches!(moved.vis, syn::Visibility::Inherited) {
                    moved.vis = syn::parse2(quote! { pub(super) })?;
                }
                files.push((
                    format!("{relative}/{ident}.rs"),
                    vec![
                        syn::parse2::<syn::Item>(quote! { use super::*; })?,
                        syn::parse2::<syn::Item>(crate_paths(
                            quote! { #moved },
                            path,
                            records,
                            names,
                        )?)?,
                    ],
                ));
                file_items.push(syn::parse2::<syn::Item>(quote! { #vis mod #ident; })?);
                file_items.push(syn::parse2::<syn::Item>(
                    quote! { #vis use self::#ident::#ident; },
                )?);
                for input in &function.sig.inputs {
                    let syn::FnArg::Typed(typed) = input else {
                        continue;
                    };
                    let (syn::Type::BareFn(filled), syn::Pat::Ident(named)) =
                        (&*typed.ty, &*typed.pat)
                    else {
                        continue;
                    };
                    let syn::ReturnType::Type(_, returned) = &filled.output else {
                        continue;
                    };
                    if !filled.inputs.is_empty() || last_ident(returned) != "Router" {
                        continue;
                    }
                    let name = &named.ident;
                    let mut modules: Vec<(&String, Vec<proc_macro2::TokenStream>)> = Vec::new();
                    for (module, _, dir) in records {
                        let (module_ident, dir_ident) =
                            (format_ident!("{}", module), format_ident!("{}", dir));
                        let merge =
                            quote! { .merge(crate::#module_ident::#dir_ident::route::route()) };
                        match modules.iter_mut().find(|(nested, _)| *nested == module) {
                            Some((_, merges)) => merges.push(merge),
                            None => modules.push((module, vec![merge])),
                        }
                    }
                    let nests = modules.iter().map(|(module, merges)| {
                        let nested = format!("/{module}");
                        quote! { .nest(#nested, Router::new() #(#merges)*) }
                    });
                    files.push((
                        format!("{relative}/{name}.rs"),
                        vec![
                            syn::parse2::<syn::Item>(quote! { use super::*; })?,
                            syn::parse2::<syn::Item>(
                                quote! { pub fn #name() -> #returned { Router::new() #(#nests)* } },
                            )?,
                        ],
                    ));
                    file_items.push(syn::parse2::<syn::Item>(quote! { pub mod #name; })?);
                }
            }
            item => file_items.push(syn::parse2::<syn::Item>(crate_paths(
                quote! { #item },
                path,
                records,
                names,
            )?)?),
        }
    }
    let target = match src.join(format!("{relative}.rs")).exists() {
        true => format!("{relative}.rs"),
        false => format!("{relative}/mod.rs"),
    };
    files.push((target, file_items));
    for (target, file_items) in files {
        let written = std::path::Path::new(out).join(&target);
        let folder = written.parent().ok_or("a code file without a folder")?;
        std::fs::create_dir_all(folder)?;
        let mut included = Vec::new();
        included_files(quote! { #(#file_items)* }, &mut included)?;
        for file in included {
            std::fs::copy(conf_dir.join(&file), folder.join(&file))?;
            println!(
                "{} included",
                std::path::Path::new(&target)
                    .with_file_name(&file)
                    .display()
            );
        }
        std::fs::write(
            &written,
            prettyplease::unparse(&syn::File {
                shebang: None,
                attrs: Vec::new(),
                items: file_items,
            }),
        )?;
        println!(
            "{target} code, {}",
            match src.join(&target).exists() {
                true => "overwrites the repo file",
                false => "new",
            }
        );
    }
    Ok(())
}

pub fn write_entity_mod(
    src: &std::path::Path,
    out: &str,
    module_name: &str,
    declarations: &[syn::Item],
) -> Result<(), Failure> {
    let target = match src.join(format!("{module_name}.rs")).exists() {
        true => format!("{module_name}.rs"),
        false => format!("{module_name}/mod.rs"),
    };
    let repo_file = src.join(&target);
    let text = match repo_file.exists() {
        true => {
            let mut text = std::fs::read_to_string(&repo_file)?;
            let declared = syn::parse_file(&text)?
                .items
                .iter()
                .filter_map(|item| match item {
                    syn::Item::Mod(module) => Some(module.ident.to_string()),
                    _ => None,
                })
                .collect::<Vec<_>>();
            for declaration in declarations {
                let syn::Item::Mod(module) = declaration else {
                    continue;
                };
                if declared.contains(&module.ident.to_string()) {
                    continue;
                }
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&format!("{}\n", quote! { #declaration }));
                println!("{target} gains mod {}", module.ident);
            }
            text
        }
        false => prettyplease::unparse(&syn::File {
            shebang: None,
            attrs: Vec::new(),
            items: declarations.to_vec(),
        }),
    };
    let written = std::path::Path::new(out).join(&target);
    std::fs::create_dir_all(written.parent().ok_or("an entity file without a folder")?)?;
    std::fs::write(&written, text)?;
    Ok(())
}

pub fn unparse(tokens: proc_macro2::TokenStream) -> Result<String, Failure> {
    Ok(prettyplease::unparse(&syn::parse2::<syn::File>(tokens)?))
}

pub fn has_ident(tokens: proc_macro2::TokenStream, name: &str) -> bool {
    tokens.into_iter().any(|tree| match tree {
        proc_macro2::TokenTree::Ident(ident) => ident == name,
        proc_macro2::TokenTree::Group(group) => has_ident(group.stream(), name),
        _ => false,
    })
}

pub fn flatten_use(
    tree: &syn::UseTree,
    prefix: proc_macro2::TokenStream,
    out: &mut Vec<(proc_macro2::TokenStream, String)>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            let ident = &path.ident;
            flatten_use(&path.tree, quote! { #prefix #ident :: }, out)
        }
        syn::UseTree::Name(name) => {
            let ident = &name.ident;
            out.push((quote! { #prefix #ident }, ident.to_string()))
        }
        syn::UseTree::Rename(rename) => {
            let (ident, alias) = (&rename.ident, &rename.rename);
            out.push((quote! { #prefix #ident as #alias }, alias.to_string()))
        }
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .for_each(|tree| flatten_use(tree, prefix.clone(), out)),
        syn::UseTree::Glob(_) => {}
    }
}

pub fn rewrite_self(
    tokens: proc_macro2::TokenStream,
    full: &syn::Ident,
) -> proc_macro2::TokenStream {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut index = 0;
    while index < trees.len() {
        match (
            &trees[index],
            trees.get(index + 1),
            trees.get(index + 2),
            trees.get(index + 3),
        ) {
            (
                proc_macro2::TokenTree::Ident(self_ident),
                Some(proc_macro2::TokenTree::Punct(first)),
                Some(proc_macro2::TokenTree::Punct(second)),
                Some(proc_macro2::TokenTree::Ident(name)),
            ) if self_ident == "Self"
                && first.as_char() == ':'
                && second.as_char() == ':'
                && name.to_string().starts_with("handle_") =>
            {
                let handler = format_ident!("{}", &name.to_string()["handle_".len()..]);
                out.extend(quote! { super::handle::#handler });
                index += 4;
            }
            (proc_macro2::TokenTree::Ident(self_ident), ..) if self_ident == "Self" => {
                out.push(proc_macro2::TokenTree::Ident(full.clone()));
                index += 1;
            }
            (proc_macro2::TokenTree::Group(group), ..) => {
                let mut rewritten =
                    proc_macro2::Group::new(group.delimiter(), rewrite_self(group.stream(), full));
                rewritten.set_span(group.span());
                out.push(proc_macro2::TokenTree::Group(rewritten));
                index += 1;
            }
            (tree, ..) => {
                out.push(tree.clone());
                index += 1;
            }
        }
    }
    out.into_iter().collect()
}

pub fn dir_of(module_name: &str, struct_name: &str) -> Result<String, Failure> {
    let snake_name = snake(struct_name);
    let endpoint_name = match struct_name.ends_with("Dto") {
        false => snake_name.as_str(),
        true => snake_name.strip_suffix("_dto").ok_or(format!(
            "conf {module_name}::{struct_name} ends in Dto but its snake name has no _dto"
        ))?,
    };
    Ok(endpoint_name
        .strip_prefix(&format!("{module_name}_"))
        .ok_or(format!(
            "conf {module_name}::{struct_name} does not start with {}",
            pascal(module_name)
        ))?
        .to_string())
}

pub fn crate_paths(
    tokens: proc_macro2::TokenStream,
    conf_path: &[String],
    records: &[(String, String, String)],
    (conf_module, db_module, kind_module): (&str, &str, &str),
) -> Result<proc_macro2::TokenStream, Failure> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    let path_sep = |at: usize| matches!((trees.get(at), trees.get(at + 1)), (Some(proc_macro2::TokenTree::Punct(first)), Some(proc_macro2::TokenTree::Punct(second))) if first.as_char() == ':' && second.as_char() == ':');
    let mut out = Vec::new();
    let mut index = 0;
    while index < trees.len() {
        let handle_call = match (&trees[index], trees.get(index + 3)) {
            (
                proc_macro2::TokenTree::Ident(record),
                Some(proc_macro2::TokenTree::Ident(handler)),
            ) if !(index >= 2 && path_sep(index - 2))
                && path_sep(index + 1)
                && handler.to_string().starts_with("handle_") =>
            {
                records
                    .iter()
                    .find(|(_, name, _)| record == name)
                    .map(|(module, _, dir)| (module, dir, handler.to_string()))
            }
            _ => None,
        };
        if let Some((module, dir, handler)) = handle_call {
            let (module, dir, handler) = (
                format_ident!("{}", module),
                format_ident!("{}", dir),
                format_ident!("{}", &handler["handle_".len()..]),
            );
            out.extend(quote! { crate::#module::#dir::handle::#handler });
            index += 4;
            continue;
        }
        match &trees[index] {
            proc_macro2::TokenTree::Ident(ident)
                if (ident == "super" && path_sep(index + 1))
                    || (ident == "crate"
                        && path_sep(index + 1)
                        && matches!(trees.get(index + 3), Some(proc_macro2::TokenTree::Ident(conf)) if conf == conf_module)
                        && path_sep(index + 4)) =>
            {
                let from_crate = ident == "crate";
                let mut supers = 0;
                let mut at = match from_crate {
                    true => index + 6,
                    false => index,
                };
                while matches!(trees.get(at), Some(proc_macro2::TokenTree::Ident(ident)) if ident == "super")
                    && path_sep(at + 1)
                {
                    supers += 1;
                    at += 3;
                }
                let mut segments = Vec::new();
                while let Some(proc_macro2::TokenTree::Ident(ident)) = trees.get(at) {
                    segments.push(ident.to_string());
                    at += 1;
                    if !(path_sep(at)
                        && matches!(trees.get(at + 2), Some(proc_macro2::TokenTree::Ident(_))))
                    {
                        break;
                    }
                    at += 2;
                }
                let at_conf = from_crate || supers == conf_path.len() + 1;
                let mut absolute =
                    match (at_conf, conf_path.len().checked_sub(supers)) {
                        (false, Some(kept)) => [conf_path[..kept].to_vec(), segments].concat(),
                        (true, _) if segments.first().is_some_and(|first| first == db_module) => {
                            segments[1..].to_vec()
                        }
                        (true, _) if segments.first().is_some_and(|first| first == kind_module) => {
                            let kind_const = segments.get(1).ok_or(format!(
                                "conf path {}::{kind_module} names no kind",
                                conf_path.join("::")
                            ))?;
                            let (module, _, dir) = records
                                .iter()
                                .find(|(_, name, _)| {
                                    format!("KIND_{}", snake(name).to_uppercase()) == *kind_const
                                })
                                .ok_or(format!("conf {kind_const} belongs to no record"))?;
                            [vec![module.clone(), dir.clone()], segments[1..].to_vec()].concat()
                        }
                        _ => return Err(format!(
                            "conf path in {} leads to {}, outside {db_module} and {kind_module}",
                            conf_path.join("::"),
                            segments.join("::")
                        )
                        .into()),
                    };
                if let Some((_, _, dir)) = records.iter().find(|(module, name, _)| {
                    absolute.len() >= 2 && *module == absolute[0] && *name == absolute[1]
                }) {
                    absolute.insert(1, dir.clone());
                }
                let segments = absolute.iter().map(|segment| format_ident!("{}", segment));
                out.extend(quote! { crate #(:: #segments)* });
                index = at;
            }
            proc_macro2::TokenTree::Group(group) => {
                let mut rewritten = proc_macro2::Group::new(
                    group.delimiter(),
                    crate_paths(
                        group.stream(),
                        conf_path,
                        records,
                        (conf_module, db_module, kind_module),
                    )?,
                );
                rewritten.set_span(group.span());
                out.push(proc_macro2::TokenTree::Group(rewritten));
                index += 1;
            }
            tree => {
                out.push(tree.clone());
                index += 1;
            }
        }
    }
    Ok(out.into_iter().collect())
}

pub fn last_ident(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
            .into_iter()
            .collect(),
        ty => quote! { #ty }.to_string(),
    }
}

pub fn item_key(item: &syn::Item) -> Option<String> {
    match item {
        syn::Item::Struct(item) => Some(format!("struct {}", item.ident)),
        syn::Item::Enum(item) => Some(format!("enum {}", item.ident)),
        syn::Item::Fn(item) => Some(format!("fn {}", item.sig.ident)),
        syn::Item::Const(item) => Some(format!("const {}", item.ident)),
        syn::Item::Static(item) => Some(format!("static {}", item.ident)),
        syn::Item::Trait(item) => Some(format!("trait {}", item.ident)),
        syn::Item::Type(item) => Some(format!("type {}", item.ident)),
        syn::Item::Mod(item) => Some(format!("mod {}", item.ident)),
        syn::Item::Impl(item) => {
            let trait_name = item
                .trait_
                .iter()
                .flat_map(|(_, path, _)| path.segments.last())
                .map(|segment| segment.ident.to_string())
                .collect::<String>();
            Some(format!(
                "impl {trait_name} for {}",
                last_ident(&item.self_ty)
            ))
        }
        _ => None,
    }
}

pub fn merge_items(repo_items: Vec<syn::Item>, conf_items: Vec<syn::Item>) -> Vec<syn::Item> {
    let mut merged = repo_items;
    let mut imported = Vec::new();
    for item in &merged {
        if let syn::Item::Use(item_use) = item {
            flatten_use(&item_use.tree, quote! {}, &mut imported);
        }
    }
    for conf_item in conf_items {
        if let syn::Item::Use(item_use) = &conf_item {
            let mut paths = Vec::new();
            flatten_use(&item_use.tree, quote! {}, &mut paths);
            if paths.iter().all(|(_, leaf)| {
                imported
                    .iter()
                    .any(|(_, imported_leaf)| imported_leaf == leaf)
            }) {
                continue;
            }
            let after_uses = merged
                .iter()
                .rposition(|item| matches!(item, syn::Item::Use(_)))
                .map_or(0, |position| position + 1);
            imported.extend(paths);
            merged.insert(after_uses, conf_item);
            continue;
        }
        let key = item_key(&conf_item);
        match merged
            .iter()
            .position(|item| key.is_some() && item_key(item) == key)
        {
            Some(position) => merged[position] = conf_item,
            None => merged.push(conf_item),
        }
    }
    merged
}

pub fn conf_traits(items: &[syn::Item], out: &mut Vec<(String, Vec<String>)>) {
    for item in items {
        match item {
            syn::Item::Trait(item_trait) => out.push((
                item_trait.ident.to_string(),
                item_trait
                    .items
                    .iter()
                    .filter_map(|trait_item| match trait_item {
                        syn::TraitItem::Fn(function) => Some(function.sig.ident.to_string()),
                        _ => None,
                    })
                    .collect(),
            )),
            syn::Item::Mod(syn::ItemMod {
                content: Some((_, child_items)),
                ..
            }) => conf_traits(child_items, out),
            _ => {}
        }
    }
}

pub fn unparse_overridden(
    tokens: proc_macro2::TokenStream,
    prefix: &str,
    overrides: &[syn::ImplItemFn],
    conf_uses: &[syn::ItemUse],
    conf_consts: &[syn::ItemConst],
    full: &syn::Ident,
    traits: &[(String, Vec<String>)],
) -> Result<String, Failure> {
    let mut file = syn::parse2::<syn::File>(tokens)?;
    let mut carried_consts = Vec::new();
    let mut imported = Vec::new();
    for item in &file.items {
        if let syn::Item::Use(item_use) = item {
            flatten_use(&item_use.tree, quote! {}, &mut imported);
        }
    }
    let imported = imported
        .into_iter()
        .map(|(_, leaf)| leaf)
        .collect::<Vec<_>>();
    let mut added: Vec<(proc_macro2::TokenStream, String)> = Vec::new();
    for item in file.items.iter_mut() {
        let syn::Item::Fn(function) = item else {
            continue;
        };
        let Some(replacement) = overrides
            .iter()
            .find(|replacement| replacement.sig.ident == format!("{prefix}{}", function.sig.ident))
        else {
            continue;
        };
        let replacement_sig = &replacement.sig;
        let mut sig =
            syn::parse2::<syn::Signature>(rewrite_self(quote! { #replacement_sig }, full))?;
        sig.ident = function.sig.ident.clone();
        let replacement_block = &replacement.block;
        let block = syn::parse2::<syn::Block>(rewrite_self(quote! { #replacement_block }, full))?;
        let used = quote! { #sig #block };
        for conf_use in conf_uses {
            let mut paths = Vec::new();
            flatten_use(&conf_use.tree, quote! {}, &mut paths);
            for (path, leaf) in paths {
                let trait_called = traits.iter().any(|(name, methods)| {
                    *name == leaf && methods.iter().any(|method| has_ident(used.clone(), method))
                });
                if (has_ident(used.clone(), &leaf) || trait_called)
                    && !imported.contains(&leaf)
                    && !added.iter().any(|(_, added_leaf)| *added_leaf == leaf)
                {
                    added.push((path, leaf));
                }
            }
        }
        for conf_const in conf_consts {
            if has_ident(used.clone(), &conf_const.ident.to_string())
                && !carried_consts
                    .iter()
                    .any(|carried: &syn::ItemConst| carried.ident == conf_const.ident)
            {
                carried_consts.push(conf_const.clone());
            }
        }
        *function = syn::ItemFn {
            attrs: replacement.attrs.clone(),
            vis: function.vis.clone(),
            sig,
            block: Box::new(block),
        };
    }
    for replacement in overrides
        .iter()
        .filter(|replacement| replacement.sig.ident.to_string().starts_with(prefix))
    {
        let replaces = file.items.iter().any(|item| matches!(item, syn::Item::Fn(function) if replacement.sig.ident == format!("{prefix}{}", function.sig.ident)));
        if !replaces {
            return Err(format!("conf {} replaces no generated fn", replacement.sig.ident).into());
        }
    }
    for carried in carried_consts.into_iter().rev() {
        file.items.insert(0, syn::Item::Const(carried));
    }
    for (path, _) in added.into_iter().rev() {
        file.items.insert(0, syn::parse2(quote! { use #path; })?);
    }
    Ok(prettyplease::unparse(&file))
}

pub type KotlinMember = (String, String);

pub fn ref_name(struct_name: &str) -> String {
    match struct_name.strip_suffix("Dto") {
        Some(name) => format!("{name}Ref"),
        None => format!("{struct_name}Ref"),
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Wire {
    Id,
    U64,
    I64,
    U32,
    I32,
    U16,
    I16,
    U8,
    I8,
    F64,
    F32,
    Text,
}

pub fn wire(field: &str, ty: &syn::Type) -> Option<Wire> {
    if is_text(ty) {
        return Some(Wire::Text);
    }
    match last_ident(ty).as_str() {
        "u64" if field == "id" || field.ends_with("_id") => Some(Wire::Id),
        "u64" => Some(Wire::U64),
        "i64" => Some(Wire::I64),
        "u32" => Some(Wire::U32),
        "i32" => Some(Wire::I32),
        "u16" => Some(Wire::U16),
        "i16" => Some(Wire::I16),
        "u8" => Some(Wire::U8),
        "i8" => Some(Wire::I8),
        "f64" => Some(Wire::F64),
        "f32" => Some(Wire::F32),
        _ => None,
    }
}

impl Wire {
    pub fn param(self) -> &'static str {
        match self {
            Wire::Id | Wire::I64 => "Long",
            Wire::U64 => "ULong",
            Wire::U32 => "UInt",
            Wire::I32 => "Int",
            Wire::U16 => "UShort",
            Wire::I16 => "Short",
            Wire::U8 => "UByte",
            Wire::I8 => "Byte",
            Wire::F64 => "Double",
            Wire::F32 => "Float",
            Wire::Text => "String",
        }
    }

    pub fn zero(self) -> &'static str {
        match self {
            Wire::Id | Wire::I64 | Wire::I32 | Wire::I16 | Wire::I8 => "0",
            Wire::U64 => "0uL",
            Wire::U32 | Wire::U16 | Wire::U8 => "0u",
            Wire::F64 => "0.0",
            Wire::F32 => "0.0f",
            Wire::Text => "\"\"",
        }
    }

    pub fn model(self) -> &'static str {
        match self {
            Wire::Id => "ULong",
            other => other.param(),
        }
    }

    pub fn read(self, at: &str, len: &str) -> String {
        match self {
            Wire::Id | Wire::U64 => format!("bytes.readLongLe({at}).toULong()"),
            Wire::I64 => format!("bytes.readLongLe({at})"),
            Wire::U32 => format!("bytes.readIntLe({at}).toUInt()"),
            Wire::I32 => format!("bytes.readIntLe({at})"),
            Wire::U16 => format!("bytes.readShortLe({at}).toUShort()"),
            Wire::I16 => format!("bytes.readShortLe({at})"),
            Wire::U8 => format!("bytes[{at}].toUByte()"),
            Wire::I8 => format!("bytes[{at}]"),
            Wire::F64 => format!("Double.fromBits(bytes.readLongLe({at}))"),
            Wire::F32 => format!("Float.fromBits(bytes.readIntLe({at}))"),
            Wire::Text => format!("bytes.text({at}, {len})"),
        }
    }

    pub fn write(self, at: &str, len: &str, value: &str) -> String {
        match self {
            Wire::Id | Wire::U64 => format!("bytes.writeLongLe({at}, {value}.toLong())"),
            Wire::I64 => format!("bytes.writeLongLe({at}, {value})"),
            Wire::U32 => format!("bytes.writeIntLe({at}, {value}.toInt())"),
            Wire::I32 => format!("bytes.writeIntLe({at}, {value})"),
            Wire::U16 => format!("bytes.writeShortLe({at}, {value}.toShort())"),
            Wire::I16 => format!("bytes.writeShortLe({at}, {value})"),
            Wire::U8 => format!("bytes[{at}] = {value}.toByte()"),
            Wire::I8 => format!("bytes[{at}] = {value}"),
            Wire::F64 => format!("bytes.writeLongLe({at}, {value}.toRawBits())"),
            Wire::F32 => format!("bytes.writeIntLe({at}, {value}.toRawBits())"),
            Wire::Text => format!("bytes.writeText({at}, {len}, {value})"),
        }
    }

    pub fn send(
        self,
        target: &str,
        at: u64,
        len: u64,
        value: &str,
    ) -> (String, Option<&'static str>) {
        match self {
            Wire::Id | Wire::I64 => (
                format!("{target}.writeLongLe({at}, {value})"),
                Some("writeLongLe"),
            ),
            Wire::U64 => (
                format!("{target}.writeLongLe({at}, {value}.toLong())"),
                Some("writeLongLe"),
            ),
            Wire::U32 => (
                format!("{target}.writeIntLe({at}, {value}.toInt())"),
                Some("writeIntLe"),
            ),
            Wire::I32 => (
                format!("{target}.writeIntLe({at}, {value})"),
                Some("writeIntLe"),
            ),
            Wire::U16 => (
                format!("{target}.writeShortLe({at}, {value}.toShort())"),
                Some("writeShortLe"),
            ),
            Wire::I16 => (
                format!("{target}.writeShortLe({at}, {value})"),
                Some("writeShortLe"),
            ),
            Wire::U8 => (format!("{target}[{at}] = {value}.toByte()"), None),
            Wire::I8 => (format!("{target}[{at}] = {value}"), None),
            Wire::F64 => (
                format!("{target}.writeLongLe({at}, {value}.toRawBits())"),
                Some("writeLongLe"),
            ),
            Wire::F32 => (
                format!("{target}.writeIntLe({at}, {value}.toRawBits())"),
                Some("writeIntLe"),
            ),
            Wire::Text => (
                format!("{target}.writeText({at}, {len}, {value})"),
                Some("writeText"),
            ),
        }
    }

    pub fn literal(self, value: i128, hex: bool) -> Option<String> {
        let digits = match hex && value >= 0 {
            true => format!("0x{value:X}"),
            false => value.to_string(),
        };
        match self {
            Wire::U8 | Wire::U16 | Wire::U32 => Some(format!("{digits}u")),
            Wire::Id | Wire::U64 => Some(format!("{digits}uL")),
            Wire::I64 => Some(format!("{digits}L")),
            Wire::I8 | Wire::I16 | Wire::I32 => Some(digits),
            Wire::F64 | Wire::F32 | Wire::Text => None,
        }
    }
}

pub fn kotlin_ops(
    struct_name: &str,
    fields: &[(String, Wire, u64, u64)],
    consts: &[(String, Wire, i128, bool)],
) -> Result<Vec<(String, u64)>, Failure> {
    let number = |name: &str, generated: u64| match consts
        .iter()
        .find(|(const_name, _, _, _)| const_name == name)
    {
        Some((_, _, value, _)) => u64::try_from(*value)
            .map_err(|_| format!("conf {struct_name}::{name} is {value}, which no ops can hold")),
        None => Ok(generated),
    };
    let mut out = Vec::new();
    for (position, (name, wire, _, _)) in fields.iter().enumerate() {
        let upper = name.to_uppercase();
        let index = number(&format!("FIELD_{upper}"), position as u64)?;
        let ops = match wire {
            Wire::Text => OPS[1..2].iter().chain(TEXT_OPS.iter()).collect::<Vec<_>>(),
            _ => OPS[1..].iter().collect::<Vec<_>>(),
        };
        for (op, code) in ops {
            let code = number(op, u64::from(*code))?;
            let shift = u32::try_from(3 * index)?;
            let value = code.checked_shl(shift).filter(|value| value >> shift == code).ok_or(format!("conf {struct_name}::FIELD_{upper} = {index} leaves no room for {op} in a 64-bit ops"))?;
            out.push((format!("OPS_{upper}_{}", &op["OP_".len()..]), value));
        }
    }
    Ok(out)
}

pub fn kotlin_head(lead: &str, name: &str, params: &[String], returns: Option<&str>) -> String {
    let returned = match returns {
        Some(returns) => format!(": {returns}"),
        None => String::new(),
    };
    match params.is_empty() {
        true => format!("    {lead}fun {name}(){returned}"),
        false => format!(
            "    {lead}fun {name}(\n{}    ){returned}",
            params
                .iter()
                .map(|param| format!("        {param},\n"))
                .collect::<String>()
        ),
    }
}

pub fn kotlin_check(name: &str, imports: &mut Vec<String>) -> String {
    imports.push("io.ktor.http.isSuccess".to_string());
    imports.push("io.ktor.client.statement.bodyAsText".to_string());
    format!(
        "        if (!response.status.isSuccess()) {{\n            val reason = response.bodyAsText()\n            logger.e {{ \"[{name}] ${{response.status}}: $reason\" }}\n            error(\"[{name}] ${{response.status}}: $reason\")\n        }}\n"
    )
}

pub fn kotlin_received(
    returns: &Option<(String, bool)>,
    models: &str,
    imports: &mut Vec<String>,
) -> String {
    match returns {
        Some((returned, true)) if returned == "ByteArray" => {
            imports.push("io.ktor.client.statement.readRawBytes".to_string());
            "        return response.readRawBytes()\n".to_string()
        }
        Some((_, true)) => {
            imports.push("io.ktor.client.statement.bodyAsText".to_string());
            "        return response.bodyAsText()\n".to_string()
        }
        Some((returned, false)) => {
            imports.push("io.ktor.client.statement.readRawBytes".to_string());
            imports.push(format!("{models}.{returned}"));
            format!("        return {returned}(response.readRawBytes())\n")
        }
        None => String::new(),
    }
}

pub fn kotlin_method(
    models: &str,
    name: &str,
    defaulted: bool,
    fields: &[&(String, Wire, u64, u64)],
    ops_offset: Option<u64>,
    returns: &Option<(String, bool)>,
    verb: &str,
    path: &str,
    size: u64,
    part: Option<&str>,
    extras: &[String],
    interface: &mut Vec<KotlinMember>,
    class: &mut Vec<KotlinMember>,
    imports: &mut Vec<String>,
) {
    if let Some(part) = part {
        return kotlin_multipart(
            models,
            name,
            verb,
            path,
            part,
            fields.iter().any(|(field, _, _, _)| field == "id"),
            extras,
            returns,
            interface,
            class,
            imports,
        );
    }
    let target = match ops_offset {
        Some(_) => "filter",
        None => "body",
    };
    let mut declared = std::iter::once("namespace: String".to_string())
        .chain(fields.iter().map(|(field, wire, _, _)| match defaulted {
            true => format!("{}: {} = {}", camel(field), wire.param(), wire.zero()),
            false => format!("{}: {}", camel(field), wire.param()),
        }))
        .collect::<Vec<_>>();
    let mut params = std::iter::once("namespace: String".to_string())
        .chain(
            fields
                .iter()
                .map(|(field, wire, _, _)| format!("{}: {}", camel(field), wire.param())),
        )
        .collect::<Vec<_>>();
    if ops_offset.is_some() {
        declared.push("ops: ULong = 0uL".to_string());
        params.push("ops: ULong".to_string());
    }
    let returned = returns.as_ref().map(|(returned, _)| returned.as_str());
    interface.push((
        format!("fun {name}"),
        format!("{}\n", kotlin_head("suspend ", name, &declared, returned)),
    ));
    let mut text = format!(
        "{} {{\n",
        kotlin_head("override suspend ", name, &params, returned)
    );
    text.push_str(&format!("        val {target} = ByteArray({size})\n"));
    for (field, wire, field_size, at) in fields {
        let (written, helper) = wire.send(target, *at, *field_size, &camel(field));
        text.push_str(&format!("        {written}\n"));
        if let Some(helper) = helper {
            imports.push(format!("{models}.{helper}"));
        }
    }
    text.push_str(&format!(
        "        val response = http.client.{verb}(\"$url/api/$namespace{path}\") {{\n"
    ));
    imports.push(format!("io.ktor.client.request.{verb}"));
    match ops_offset {
        Some(ops_offset) => {
            text = text.replace(&format!("        val response = http.client.{verb}("), &format!("        {target}.writeLongLe({ops_offset}, ops.toLong())\n        val response = http.client.{verb}("));
            text.push_str(&format!(
                "            header(\"filter\", {target}.toHexString())\n"
            ));
            imports.push(format!("{models}.writeLongLe"));
            imports.push("io.ktor.client.request.header".to_string());
        }
        None => {
            text.push_str("            contentType(ContentType.Application.OctetStream)\n");
            text.push_str(&format!("            setBody({target})\n"));
            for import in [
                "io.ktor.client.request.setBody",
                "io.ktor.http.ContentType",
                "io.ktor.http.contentType",
            ] {
                imports.push(import.to_string());
            }
        }
    }
    text.push_str("        }\n");
    text.push_str(&kotlin_check(name, imports));
    text.push_str(&kotlin_received(returns, models, imports));
    text.push_str("    }\n");
    class.push((format!("fun {name}"), text));
}

pub fn kotlin_multipart(
    models: &str,
    name: &str,
    verb: &str,
    path: &str,
    part: &str,
    identified: bool,
    extras: &[String],
    returns: &Option<(String, bool)>,
    interface: &mut Vec<KotlinMember>,
    class: &mut Vec<KotlinMember>,
    imports: &mut Vec<String>,
) {
    let mut params = match identified {
        true => vec![
            "namespace: String".to_string(),
            "id: Long".to_string(),
            "bytes: ByteArray".to_string(),
        ],
        false => vec![
            "namespace: String".to_string(),
            "bytes: ByteArray".to_string(),
        ],
    };
    let mut declared = params.clone();
    for extra in extras {
        declared.push(format!("{}: String? = null", camel(extra)));
        params.push(format!("{}: String?", camel(extra)));
    }
    let returned = returns.as_ref().map(|(returned, _)| returned.as_str());
    interface.push((
        format!("fun {name}"),
        format!("{}\n", kotlin_head("suspend ", name, &declared, returned)),
    ));
    let mut text = format!(
        "{} {{\n",
        kotlin_head("override suspend ", name, &params, returned)
    );
    text.push_str("        val response = http.client.submitFormWithBinaryData(\n");
    text.push_str(&format!(
        "            url = \"$url/api/$namespace{path}\",\n"
    ));
    text.push_str("            formData = formData {\n");
    if identified {
        text.push_str("                append(\"id\", id.toString())\n");
    }
    for extra in extras {
        text.push_str(&format!(
            "                if ({} != null) append(\"{extra}\", {})\n",
            camel(extra),
            camel(extra)
        ));
    }
    text.push_str("                append(\n");
    text.push_str(&format!("                    \"{part}\",\n"));
    text.push_str(
        "                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },\n",
    );
    text.push_str("                )\n");
    text.push_str("            },\n");
    text.push_str(&format!(
        "        ) {{\n            method = HttpMethod.{}\n        }}\n",
        pascal(verb)
    ));
    text.push_str(&kotlin_check(name, imports));
    text.push_str(&kotlin_received(returns, models, imports));
    text.push_str("    }\n");
    class.push((format!("fun {name}"), text));
    for import in [
        "io.ktor.http.HttpMethod",
        "io.ktor.client.request.forms.InputProvider",
        "io.ktor.client.request.forms.formData",
        "io.ktor.client.request.forms.submitFormWithBinaryData",
        "io.ktor.utils.io.core.ByteReadPacket",
    ] {
        imports.push(import.to_string());
    }
}

pub fn kotlin_record(
    models: &str,
    module_name: &str,
    dir_name: &str,
    record_ref: &str,
    size: u64,
    fields: &[(String, Wire, u64, u64)],
    ops: &[(String, u64)],
    id_size: u64,
    ops_offset: u64,
    multipart: &[(String, String)],
    extra: &[(String, String)],
    interface: &mut Vec<KotlinMember>,
    class: &mut Vec<KotlinMember>,
    imports: &mut Vec<String>,
) {
    let name = pascal(dir_name);
    let path = format!("/{module_name}/{}", dir_name.replace('_', "-"));
    let part_of = |handler: &str| {
        multipart
            .iter()
            .find(|(multipart_handler, _)| multipart_handler == handler)
            .map(|(_, part)| part.as_str())
    };
    let extras_of = |handler: &str| {
        extra
            .iter()
            .filter(|(extra_handler, _)| extra_handler == handler)
            .map(|(_, part)| part.clone())
            .collect::<Vec<_>>()
    };
    let returns = Some((record_ref.to_string(), false));
    let every = fields.iter().collect::<Vec<_>>();
    let payload = fields
        .iter()
        .filter(|(field, _, _, _)| field != "id")
        .collect::<Vec<_>>();

    let mut object = format!("    object {name} {{\n");
    for (op, value) in ops {
        object.push_str(&format!("        const val {op}: ULong = 0x{value:X}uL\n"));
    }
    object.push_str("    }\n");
    interface.push((format!("object {name}"), object));

    for (method, handler, defaulted, sent, ops_offset, returns, verb) in [
        (
            camel(dir_name),
            dir_name.to_string(),
            true,
            &every,
            Some(ops_offset),
            returns.clone(),
            "get",
        ),
        (
            format!("create{name}"),
            format!("post_{dir_name}"),
            false,
            &payload,
            None,
            returns.clone(),
            "post",
        ),
        (
            format!("update{name}"),
            format!("put_{dir_name}"),
            false,
            &every,
            None,
            None,
            "put",
        ),
    ] {
        kotlin_method(
            models,
            &method,
            defaulted,
            sent,
            ops_offset,
            &returns,
            verb,
            &path,
            size,
            part_of(&handler),
            &extras_of(&handler),
            interface,
            class,
            imports,
        );
    }
    for field in &payload {
        let (field_name, wire, field_size, _) = field;
        let method = format!("patch{name}{}", pascal(field_name));
        let field_path = format!("{path}/{}", field_name.replace('_', "-"));
        let sent = [
            ("id".to_string(), Wire::Id, id_size, 0),
            (field_name.clone(), *wire, *field_size, id_size),
        ];
        kotlin_method(
            models,
            &method,
            false,
            &sent.iter().collect::<Vec<_>>(),
            None,
            &None,
            "patch",
            &field_path,
            id_size + field_size,
            part_of(&format!("patch_{dir_name}_{field_name}")),
            &extras_of(&format!("patch_{dir_name}_{field_name}")),
            interface,
            class,
            imports,
        );
    }
}

pub fn kotlin_dto(
    models: &str,
    module_name: &str,
    dir_name: &str,
    size: u64,
    fields: &[(String, Wire, u64, u64)],
    returns: &Option<(String, bool)>,
    multipart: Option<&str>,
    interface: &mut Vec<KotlinMember>,
    class: &mut Vec<KotlinMember>,
    imports: &mut Vec<String>,
) {
    let method = camel(dir_name);
    let path = format!("/{module_name}/{}", dir_name.replace('_', "-"));
    match multipart {
        Some(part) => kotlin_dto_multipart(
            models, &method, &path, size, part, fields, returns, interface, class, imports,
        ),
        None => kotlin_method(
            models,
            &method,
            false,
            &fields.iter().collect::<Vec<_>>(),
            None,
            returns,
            "post",
            &path,
            size,
            None,
            &[],
            interface,
            class,
            imports,
        ),
    }
}

pub fn kotlin_dto_multipart(
    models: &str,
    name: &str,
    path: &str,
    size: u64,
    part: &str,
    fields: &[(String, Wire, u64, u64)],
    returns: &Option<(String, bool)>,
    interface: &mut Vec<KotlinMember>,
    class: &mut Vec<KotlinMember>,
    imports: &mut Vec<String>,
) {
    let params = std::iter::once("namespace: String".to_string())
        .chain(
            fields
                .iter()
                .map(|(field, wire, _, _)| format!("{}: {}", camel(field), wire.param())),
        )
        .chain(std::iter::once("bytes: ByteArray".to_string()))
        .collect::<Vec<_>>();
    let returned = returns.as_ref().map(|(returned, _)| returned.as_str());
    interface.push((
        format!("fun {name}"),
        format!("{}\n", kotlin_head("suspend ", name, &params, returned)),
    ));
    let mut text = format!(
        "{} {{\n",
        kotlin_head("override suspend ", name, &params, returned)
    );
    text.push_str(&format!("        val body = ByteArray({size})\n"));
    for (field, wire, field_size, at) in fields {
        let (written, helper) = wire.send("body", *at, *field_size, &camel(field));
        text.push_str(&format!("        {written}\n"));
        if let Some(helper) = helper {
            imports.push(format!("{models}.{helper}"));
        }
    }
    text.push_str("        val response = http.client.submitFormWithBinaryData(\n");
    text.push_str(&format!(
        "            url = \"$url/api/$namespace{path}\",\n"
    ));
    text.push_str("            formData = formData {\n");
    text.push_str("                append(\n");
    text.push_str("                    \"dto\",\n");
    text.push_str(
        "                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },\n",
    );
    text.push_str("                )\n");
    text.push_str("                append(\n");
    text.push_str(&format!("                    \"{part}\",\n"));
    text.push_str(
        "                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },\n",
    );
    text.push_str("                )\n");
    text.push_str("            },\n");
    text.push_str("        ) {\n            method = HttpMethod.Post\n        }\n");
    text.push_str(&kotlin_check(name, imports));
    text.push_str(&kotlin_received(returns, models, imports));
    text.push_str("    }\n");
    class.push((format!("fun {name}"), text));
    for import in [
        "io.ktor.http.HttpMethod",
        "io.ktor.client.request.forms.InputProvider",
        "io.ktor.client.request.forms.formData",
        "io.ktor.client.request.forms.submitFormWithBinaryData",
        "io.ktor.utils.io.core.ByteReadPacket",
    ] {
        imports.push(import.to_string());
    }
}

pub fn handle_returns(
    struct_name: &str,
    function: &syn::ImplItemFn,
    records: &[(String, String, String)],
) -> Result<Option<(String, bool)>, Failure> {
    let refused = || {
        format!(
            "conf {struct_name}::{} returns a type with no Kotlin counterpart",
            function.sig.ident
        )
    };
    let syn::ReturnType::Type(_, returned) = &function.sig.output else {
        return Ok(None);
    };
    let inner = |ty: &syn::Type, wrapper: &str| match ty {
        syn::Type::Path(path) => match path.path.segments.last() {
            Some(segment) if segment.ident == wrapper => match &segment.arguments {
                syn::PathArguments::AngleBracketed(arguments) => {
                    arguments.args.iter().find_map(|argument| match argument {
                        syn::GenericArgument::Type(ty) => Some(ty.clone()),
                        _ => None,
                    })
                }
                _ => None,
            },
            _ => None,
        },
        _ => None,
    };
    let sent = inner(returned, "Result").ok_or_else(refused)?;
    let bytes = inner(&sent, "Vec").is_some_and(|element| last_ident(&element) == "u8")
        || last_ident(&sent) == "Bytes";
    let sent = match inner(&sent, "Vec") {
        Some(element) => element,
        None => sent,
    };
    match &sent {
        syn::Type::Tuple(tuple) if tuple.elems.is_empty() => Ok(None),
        _ if bytes => Ok(Some(("ByteArray".to_string(), true))),
        sent if last_ident(sent) == "String" => Ok(Some(("String".to_string(), true))),
        sent => match records.iter().find(|(_, name, _)| {
            *name == last_ident(sent) || (last_ident(sent) == "Self" && name == struct_name)
        }) {
            Some((_, name, _)) => Ok(Some((ref_name(name), false))),
            None => Err(refused().into()),
        },
    }
}

pub fn named_part(tokens: proc_macro2::TokenStream) -> Result<Option<String>, Failure> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    for (index, tree) in trees.iter().enumerate() {
        match (
            tree,
            trees.get(index + 1),
            trees.get(index + 2),
            trees.get(index + 3),
            trees.get(index + 4),
            trees.get(index + 5),
        ) {
            (
                proc_macro2::TokenTree::Ident(name),
                Some(proc_macro2::TokenTree::Group(called)),
                Some(proc_macro2::TokenTree::Punct(first)),
                Some(proc_macro2::TokenTree::Punct(second)),
                Some(proc_macro2::TokenTree::Ident(some)),
                Some(proc_macro2::TokenTree::Group(wanted)),
            ) if name == "name"
                && called.stream().is_empty()
                && first.as_char() == '='
                && second.as_char() == '='
                && some == "Some" =>
            {
                return Ok(Some(syn::parse2::<syn::LitStr>(wanted.stream())?.value()));
            }
            (proc_macro2::TokenTree::Group(group), ..) => {
                if let Some(part) = named_part(group.stream())? {
                    return Ok(Some(part));
                }
            }
            _ => {}
        }
    }
    Ok(None)
}

pub fn named_parts(
    tokens: proc_macro2::TokenStream,
    found: &mut Vec<String>,
) -> Result<(), Failure> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    for (index, tree) in trees.iter().enumerate() {
        match (
            tree,
            trees.get(index + 1),
            trees.get(index + 2),
            trees.get(index + 3),
            trees.get(index + 4),
            trees.get(index + 5),
        ) {
            (
                proc_macro2::TokenTree::Ident(name),
                Some(proc_macro2::TokenTree::Group(called)),
                Some(proc_macro2::TokenTree::Punct(first)),
                Some(proc_macro2::TokenTree::Punct(second)),
                Some(proc_macro2::TokenTree::Ident(some)),
                Some(proc_macro2::TokenTree::Group(wanted)),
            ) if name == "name"
                && called.stream().is_empty()
                && first.as_char() == '='
                && second.as_char() == '='
                && some == "Some" =>
            {
                found.push(syn::parse2::<syn::LitStr>(wanted.stream())?.value());
            }
            (proc_macro2::TokenTree::Group(group), ..) => named_parts(group.stream(), found)?,
            _ => {}
        }
    }
    Ok(())
}

pub fn extra_parts(function: &syn::ImplItemFn) -> Result<Vec<String>, Failure> {
    let block = &function.block;
    let mut found = Vec::new();
    named_parts(quote! { #block }, &mut found)?;
    Ok(found
        .into_iter()
        .skip(1)
        .filter(|part| part != "id" && part != "dto")
        .collect())
}

pub fn multipart_part(
    struct_name: &str,
    function: &syn::ImplItemFn,
) -> Result<Option<String>, Failure> {
    let takes_form = function.sig.inputs.iter().any(
        |input| matches!(input, syn::FnArg::Typed(typed) if last_ident(&typed.ty) == "Multipart"),
    );
    if !takes_form {
        return Ok(None);
    }
    let block = &function.block;
    match named_part(quote! { #block })? {
        Some(part) => Ok(Some(part)),
        None => Err(format!(
            "conf {struct_name}::{} takes a Multipart but never names the part it reads",
            function.sig.ident
        )
        .into()),
    }
}

pub fn kotlin_model(
    struct_name: &str,
    struct_ref: &str,
    upper: &str,
    size: u64,
    fields: &[(String, Wire, bool, u64, u64)],
    consts: &[(String, Wire, i128, bool)],
) -> Result<
    (
        Vec<(u8, String, String)>,
        Vec<KotlinMember>,
        Vec<KotlinMember>,
    ),
    Failure,
> {
    let constant = |field: &str| field.trim_start_matches('_').to_uppercase();
    let stride = format!("{upper}_RECORD_STRIDE");
    let mut top = Vec::new();
    for (field, _, _, _, offset) in fields {
        top.push((
            0,
            format!("val OFF_{}", constant(field)),
            format!("private const val OFF_{} = {offset}\n", constant(field)),
        ));
    }
    for (field, wire, public, field_size, _) in fields {
        if *wire == Wire::Text && *public {
            top.push((
                1,
                format!("val LEN_{}", constant(field)),
                format!("private const val LEN_{} = {field_size}\n", constant(field)),
            ));
        }
    }
    top.push((
        2,
        format!("val {stride}"),
        format!("const val {stride} = {size}\n"),
    ));
    let group_of = |name: &str| {
        fields
            .iter()
            .filter(|(field, _, _, _, _)| name.starts_with(&format!("{}_", constant(field))))
            .map(|(field, _, _, _, _)| field.clone())
            .max_by_key(|field| field.len())
    };
    let mut groups: Vec<String> = Vec::new();
    for (name, wire, value, hex) in consts {
        let literal = wire.literal(*value, *hex).ok_or(format!(
            "conf {struct_name}::{name} has a type Kotlin holds no constant of"
        ))?;
        let group = match name.split('_').next() {
            Some(first) if group_of(name).is_none() => first.to_string(),
            _ => group_of(name).into_iter().collect::<String>(),
        };
        let position = match groups.iter().position(|known| *known == group) {
            Some(position) => position,
            None => {
                groups.push(group);
                groups.len() - 1
            }
        };
        top.push((
            3 + u8::try_from(position)?,
            format!("val {upper}_{name}"),
            format!("const val {upper}_{name}: {} = {literal}\n", wire.model()),
        ));
    }

    let mut members = Vec::new();
    members.push((
        "val size".to_string(),
        format!("    val size: Int get() = bytes.size / {stride}\n"),
    ));
    members.push((
        "fun offsetOf".to_string(),
        format!("    private fun offsetOf(index: Int, baseOffset: Int): Int {{\n        require(index in 0 until size) {{ \"Index out of bounds: $index\" }}\n        return baseOffset + index * {stride}\n    }}\n"),
    ));
    for (field, wire, public, _, _) in fields {
        let at = format!("offsetOf(index, baseOffset) + OFF_{}", constant(field));
        let name = camel(field.trim_start_matches('_'));
        let text = match public {
            true => format!(
                "    fun {name}(index: Int = 0, baseOffset: Int = 0): {} = {}\n",
                wire.model(),
                wire.read(&at, &format!("LEN_{}", constant(field)))
            ),
            false => format!("    fun {name}(index: Int = 0, baseOffset: Int = 0): Int = {at}\n"),
        };
        members.push((format!("fun {name}"), text));
    }
    let public = fields
        .iter()
        .filter(|(_, _, public, _, _)| *public)
        .collect::<Vec<_>>();
    let mut write =
        "    fun write(\n        index: Int = 0,\n        baseOffset: Int = 0,\n".to_string();
    for (field, wire, _, _, _) in &public {
        write.push_str(&format!(
            "        {}: {} = {}(index, baseOffset),\n",
            camel(field),
            wire.model(),
            camel(field)
        ));
    }
    write.push_str("    ) {\n        val offset = offsetOf(index, baseOffset)\n");
    for (field, wire, _, _, _) in &public {
        write.push_str(&format!(
            "        {}\n",
            wire.write(
                &format!("offset + OFF_{}", constant(field)),
                &format!("LEN_{}", constant(field)),
                &camel(field)
            )
        ));
    }
    write.push_str("    }\n");
    members.push(("fun write".to_string(), write));

    let mut labels = Vec::new();
    for (field, wire, public, _, _) in fields {
        if *wire != Wire::U8 || !*public {
            continue;
        }
        let named = consts
            .iter()
            .filter(|(name, const_wire, _, _)| {
                *const_wire == Wire::U8 && group_of(name).is_some_and(|group| group == *field)
            })
            .collect::<Vec<_>>();
        if named.is_empty() {
            continue;
        }
        let name = format!(
            "{}{}Label",
            camel(&snake(
                struct_ref
                    .strip_suffix("Ref")
                    .ok_or("a ref name without Ref")?
            )),
            pascal(field)
        );
        labels.push((
            format!("fun {name}"),
            kotlin_label(
                &format!("{struct_name}.{field}"),
                &name,
                &camel(field),
                upper,
                &named,
            )?,
        ));
    }
    Ok((top, members, labels))
}

pub fn has_bits(tokens: proc_macro2::TokenStream) -> bool {
    tokens.into_iter().any(|tree| match tree {
        proc_macro2::TokenTree::Punct(punct) => {
            ['<', '>', '|', '&', '^', '!'].contains(&punct.as_char())
        }
        proc_macro2::TokenTree::Literal(literal) => ["0x", "0b", "0o"]
            .iter()
            .any(|radix| literal.to_string().starts_with(radix)),
        proc_macro2::TokenTree::Group(group) => has_bits(group.stream()),
        proc_macro2::TokenTree::Ident(_) => false,
    })
}

pub fn is_decimal(expr: &syn::Expr) -> bool {
    !has_bits(quote! { #expr })
}

pub fn kotlin_label(
    owner: &str,
    function: &str,
    value: &str,
    upper: &str,
    named: &[&(String, Wire, i128, bool)],
) -> Result<String, Failure> {
    for (index, (name, _, number, _)) in named.iter().enumerate() {
        if let Some((earlier, _, _, _)) = named[..index]
            .iter()
            .find(|(_, _, earlier, _)| earlier == number)
        {
            return Err(format!("conf {owner} gives {number} two names, {earlier} and {name}, so it has no one label").into());
        }
    }
    let mut text = format!("fun {function}({value}: UByte): String = when ({value}) {{\n");
    for (name, _, _, _) in named {
        text.push_str(&format!("    {upper}_{name} -> \"{upper}_{name}\"\n"));
    }
    text.push_str(&format!("    else -> error(\"{owner} ${value}\")\n}}\n"));
    Ok(text)
}

pub fn kotlin_constants(
    package: &str,
    module_name: &str,
    consts: &[(String, Wire, i128, bool)],
) -> Result<(String, usize), Failure> {
    let upper = module_name.to_uppercase();
    let word = |name: &str| name.split('_').next().into_iter().collect::<String>();
    let mut text = format!("package {package}\n\n");
    let mut words: Vec<String> = Vec::new();
    for (index, (name, wire, value, hex)) in consts.iter().enumerate() {
        let literal = wire.literal(*value, *hex).ok_or(format!(
            "conf {module_name}::{name} has a type Kotlin holds no constant of"
        ))?;
        if index > 0 && word(&consts[index - 1].0) != word(name) {
            text.push('\n');
        }
        text.push_str(&format!(
            "const val {upper}_{name}: {} = {literal}\n",
            wire.model()
        ));
        if !words.contains(&word(name)) {
            words.push(word(name));
        }
    }
    let mut labels = 0;
    for group in words {
        let named = consts
            .iter()
            .filter(|(name, wire, _, _)| {
                *wire == Wire::U8 && word(name) == group && name.len() > group.len()
            })
            .collect::<Vec<_>>();
        if named.len() < 2 {
            continue;
        }
        let lower = group.to_lowercase();
        text.push('\n');
        text.push_str(&kotlin_label(
            &format!("{module_name}.{lower}"),
            &format!("{}{}Label", camel(module_name), pascal(&lower)),
            &camel(&lower),
            &upper,
            &named,
        )?);
        labels += 1;
    }
    Ok((text, labels))
}

pub fn kotlin_model_file(
    package: &str,
    struct_ref: &str,
    top: &[(u8, String, String)],
    members: &[KotlinMember],
    labels: &[KotlinMember],
) -> String {
    let mut text = format!("package {package}\n\nimport kotlin.jvm.JvmInline\n\n");
    for (index, (group, _, declaration)) in top.iter().enumerate() {
        if index > 0 && top[index - 1].0 != *group {
            text.push('\n');
        }
        text.push_str(declaration);
    }
    text.push_str(&format!(
        "\n@JvmInline\nvalue class {struct_ref}(val bytes: ByteArray) {{\n"
    ));
    for (_, member) in members {
        text.push('\n');
        text.push_str(member);
    }
    text.push_str("}\n");
    for (_, label) in labels {
        text.push('\n');
        text.push_str(label);
    }
    text
}

pub fn kotlin_service(
    package: &str,
    module_name: &str,
    interface: &[KotlinMember],
    class: &[KotlinMember],
    imports: &[String],
) -> Result<String, Failure> {
    let interface_name = format!("{}Service", pascal(module_name));
    let class_name = format!("Real{interface_name}");
    for (index, (key, _)) in class.iter().enumerate() {
        if class[..index].iter().any(|(earlier, _)| earlier == key) {
            return Err(
                format!("conf {module_name} gives {class_name} two members named {key}").into(),
            );
        }
    }
    let mut wanted = imports.to_vec();
    wanted.sort();
    wanted.dedup();
    let mut text = format!("package {package}\n\n");
    for import in &wanted {
        text.push_str(&format!("import {import}\n"));
    }
    text.push_str(&format!("\ninterface {interface_name} {{\n"));
    for (_, member) in interface {
        text.push_str(member);
    }
    text.push_str(&format!("}}\n\nfun create{class_name}(kv: KvService, http: HttpService): {interface_name} = {class_name}(kv, http)\n\n"));
    text.push_str(&format!("class {class_name}(\n    private val kv: KvService,\n    private val http: HttpService,\n    private val logger: LoggerService = createRealLoggerService(\"{class_name}\"),\n    private val url: String = kv.apiUrl,\n) : {interface_name} {{\n"));
    for (_, member) in class {
        text.push('\n');
        text.push_str(member);
    }
    text.push_str("}\n");
    Ok(text)
}

impl Wire {
    pub fn arg(self) -> &'static str {
        match self {
            Wire::Id | Wire::I64 => "long",
            Wire::U64 => "ulong",
            Wire::U32 => "uint",
            Wire::I32 => "int",
            Wire::U16 => "ushort",
            Wire::I16 => "short",
            Wire::U8 => "ubyte",
            Wire::I8 => "byte",
            Wire::F64 => "double",
            Wire::F32 => "float",
            Wire::Text => "text",
        }
    }
}

pub const BRIDGE_PARTS: [&str; 10] = [
    r#"
interface UiBridge {
    suspend fun call(name: String, namespace: String, args: Map<String, Any?>): Any?
    fun field(ref: Any?, name: String, index: Int): Any?
    fun size(ref: Any?): Int
    fun fields(ref: Any?): List<String>
    fun ops(name: String, ops: List<String>): ULong
    fun constant(name: String): Any
}

fun createRealUiBridge(
"#,
    r#"): UiBridge = RealUiBridge(
"#,
    r#")

class RealUiBridge(
"#,
    r#") : UiBridge {
    override suspend fun call(name: String, namespace: String, args: Map<String, Any?>): Any? = when (name) {
"#,
    r#"        else -> error("no service call named $name")
    }

    override fun field(ref: Any?, name: String, index: Int): Any? = when (ref) {
"#,
    r#"        else -> error("not a ref: $ref")
    }

    override fun size(ref: Any?): Int = when (ref) {
"#,
    r#"        else -> error("not a ref: $ref")
    }

    override fun fields(ref: Any?): List<String> = when (ref) {
"#,
    r#"        else -> error("not a ref: $ref")
    }

    override fun ops(name: String, ops: List<String>): ULong = when (name) {
"#,
    r#"        else -> error("no ops for $name")
    }

    override fun constant(name: String): Any = when (name) {
"#,
    r#"        else -> error("no constant named $name")
    }
}

private fun Map<String, Any?>.number(key: String): Double = when (val value = this[key]) {
    is Double -> value
    is Float -> value.toDouble()
    is Long -> value.toDouble()
    is Int -> value.toDouble()
    is Short -> value.toDouble()
    is Byte -> value.toDouble()
    is ULong -> value.toDouble()
    is UInt -> value.toDouble()
    is UShort -> value.toDouble()
    is UByte -> value.toDouble()
    null -> error("the call has no $key")
    else -> error("$key is not a number")
}

private fun Map<String, Any?>.long(key: String): Long = number(key).toLong()
private fun Map<String, Any?>.long(key: String, absent: Long): Long = if (containsKey(key)) long(key) else absent
private fun Map<String, Any?>.ulong(key: String): ULong = number(key).toULong()
private fun Map<String, Any?>.ulong(key: String, absent: ULong): ULong = if (containsKey(key)) ulong(key) else absent
private fun Map<String, Any?>.uint(key: String): UInt = number(key).toUInt()
private fun Map<String, Any?>.uint(key: String, absent: UInt): UInt = if (containsKey(key)) uint(key) else absent
private fun Map<String, Any?>.int(key: String): Int = number(key).toInt()
private fun Map<String, Any?>.int(key: String, absent: Int): Int = if (containsKey(key)) int(key) else absent
private fun Map<String, Any?>.ushort(key: String): UShort = number(key).toInt().toUShort()
private fun Map<String, Any?>.ushort(key: String, absent: UShort): UShort = if (containsKey(key)) ushort(key) else absent
private fun Map<String, Any?>.short(key: String): Short = number(key).toInt().toShort()
private fun Map<String, Any?>.short(key: String, absent: Short): Short = if (containsKey(key)) short(key) else absent
private fun Map<String, Any?>.ubyte(key: String): UByte = number(key).toInt().toUByte()
private fun Map<String, Any?>.ubyte(key: String, absent: UByte): UByte = if (containsKey(key)) ubyte(key) else absent
private fun Map<String, Any?>.byte(key: String): Byte = number(key).toInt().toByte()
private fun Map<String, Any?>.byte(key: String, absent: Byte): Byte = if (containsKey(key)) byte(key) else absent
private fun Map<String, Any?>.double(key: String): Double = number(key)
private fun Map<String, Any?>.double(key: String, absent: Double): Double = if (containsKey(key)) double(key) else absent
private fun Map<String, Any?>.float(key: String): Float = number(key).toFloat()
private fun Map<String, Any?>.float(key: String, absent: Float): Float = if (containsKey(key)) float(key) else absent
private fun Map<String, Any?>.text(key: String): String = when (val value = this[key]) {
    is String -> value
    null -> error("the call has no $key")
    else -> error("$key is not text")
}
private fun Map<String, Any?>.text(key: String, absent: String): String = if (containsKey(key)) text(key) else absent
private fun Map<String, Any?>.bytes(key: String): ByteArray = when (val value = this[key]) {
    is ByteArray -> value
    is String -> value.encodeToByteArray()
    null -> error("the call has no $key")
    else -> error("$key is not bytes")
}
private fun Map<String, Any?>.list(key: String): List<String> = when (val value = this[key]) {
    is List<*> -> value.map { item -> if (item is String) item else error("$key holds something that is not text") }
    null -> emptyList()
    else -> error("$key is not a list")
}
"#,
];

pub fn bridge_part(
    dir: &std::path::Path,
    name: &str,
) -> Result<std::io::BufWriter<std::fs::File>, Failure> {
    let mut path = dir.to_path_buf();
    path.push(name);
    Ok(std::io::BufWriter::new(std::fs::File::create(path)?))
}

pub fn bridge_copy(
    dir: &std::path::Path,
    name: &str,
    out: &mut impl std::io::Write,
) -> Result<(), Failure> {
    let mut path = dir.to_path_buf();
    path.push(name);
    std::io::copy(&mut std::fs::File::open(&path)?, out)?;
    std::fs::remove_file(&path)?;
    Ok(())
}

pub fn bridge_ref<N: AsRef<str>>(
    refs: &mut impl std::io::Write,
    sizes: &mut impl std::io::Write,
    names: &mut impl std::io::Write,
    imports: &mut impl std::io::Write,
    models: &str,
    struct_ref: &str,
    fields: &[(N, Wire, bool, u64, u64)],
) -> Result<(), Failure> {
    writeln!(imports, "import {models}.{struct_ref}")?;
    writeln!(refs, "        is {struct_ref} -> when (name) {{")?;
    for (name, _, public, _, _) in fields {
        if !*public || name.as_ref() == "kind" {
            continue;
        }
        writeln!(
            refs,
            "            \"{}\" -> ref.{}(index)",
            name.as_ref(),
            camel(name.as_ref())
        )?;
    }
    writeln!(
        refs,
        "            else -> error(\"no field $name on {struct_ref}\")"
    )?;
    writeln!(refs, "        }}")?;
    writeln!(sizes, "        is {struct_ref} -> ref.size")?;
    write!(names, "        is {struct_ref} -> listOf(")?;
    for (index, (name, _, _, _, _)) in fields
        .iter()
        .filter(|(name, _, public, _, _)| *public && name.as_ref() != "kind")
        .enumerate()
    {
        if index > 0 {
            write!(names, ", ")?;
        }
        write!(names, "\"{}\"", name.as_ref())?;
    }
    writeln!(names, ")")?;
    Ok(())
}

pub fn bridge_consts<N: AsRef<str>>(
    consts: &mut impl std::io::Write,
    imports: &mut impl std::io::Write,
    models: &str,
    upper: &str,
    mirrored: &[(N, Wire, i128, bool)],
) -> Result<(), Failure> {
    for (name, _, _, _) in mirrored {
        writeln!(imports, "import {models}.{upper}_{}", name.as_ref())?;
        writeln!(
            consts,
            "        \"{upper}_{}\" -> {upper}_{}",
            name.as_ref(),
            name.as_ref()
        )?;
    }
    Ok(())
}

pub fn bridge_args<N: AsRef<str>>(
    calls: &mut impl std::io::Write,
    fields: &[(N, Wire, u64, u64)],
    defaulted: bool,
    skip_id: bool,
) -> Result<(), Failure> {
    for (name, wire, _, _) in fields {
        if skip_id && name.as_ref() == "id" {
            continue;
        }
        match defaulted {
            true => write!(
                calls,
                ", {} = args.{}(\"{}\", {})",
                camel(name.as_ref()),
                wire.arg(),
                name.as_ref(),
                wire.zero()
            )?,
            false => write!(
                calls,
                ", {} = args.{}(\"{}\")",
                camel(name.as_ref()),
                wire.arg(),
                name.as_ref()
            )?,
        }
    }
    Ok(())
}

pub fn bridge_record<N: AsRef<str>, O: AsRef<str>, H: AsRef<str>, P: AsRef<str>>(
    calls: &mut impl std::io::Write,
    ops_out: &mut impl std::io::Write,
    module_name: &str,
    dir_name: &str,
    fields: &[(N, Wire, u64, u64)],
    ops: &[(O, u64)],
    multipart: &[(H, P)],
    extra: &[(String, String)],
) -> Result<(), Failure> {
    let extras = |calls: &mut dyn std::io::Write, handler: &str| -> Result<(), Failure> {
        for (_, part) in extra
            .iter()
            .filter(|(extra_handler, _)| extra_handler == handler)
        {
            write!(
                calls,
                ", {} = if (args.containsKey(\"{part}\")) args.text(\"{part}\") else null",
                camel(part)
            )?;
        }
        Ok(())
    };
    let is_part = |prefix: &str, field: Option<&str>| {
        multipart.iter().any(|(handler, _)| {
            handler
                .as_ref()
                .strip_prefix(prefix)
                .and_then(|rest| rest.strip_prefix(dir_name))
                .is_some_and(|rest| match field {
                    Some(field) => rest.strip_prefix('_') == Some(field),
                    None => rest.is_empty(),
                })
        })
    };
    write!(
        calls,
        "        \"{module_name}.{dir_name}\" -> {module_name}.{}(namespace = namespace",
        camel(dir_name)
    )?;
    bridge_args(calls, fields, true, false)?;
    writeln!(
        calls,
        ", ops = ops(\"{module_name}.{dir_name}\", args.list(\"ops\")))"
    )?;
    write!(
        calls,
        "        \"{module_name}.create_{dir_name}\" -> {module_name}.create{}(namespace = namespace",
        pascal(dir_name)
    )?;
    match is_part("post_", None) {
        true => {
            write!(calls, ", bytes = args.bytes(\"bytes\")")?;
            extras(calls, &format!("post_{dir_name}"))?;
        }
        false => bridge_args(calls, fields, false, true)?,
    }
    writeln!(calls, ")")?;
    write!(
        calls,
        "        \"{module_name}.update_{dir_name}\" -> {module_name}.update{}(namespace = namespace",
        pascal(dir_name)
    )?;
    match is_part("put_", None) {
        true => {
            write!(
                calls,
                ", id = args.long(\"id\"), bytes = args.bytes(\"bytes\")"
            )?;
            extras(calls, &format!("put_{dir_name}"))?;
        }
        false => bridge_args(calls, fields, false, false)?,
    }
    writeln!(calls, ")")?;
    for (name, wire, _, _) in fields {
        if name.as_ref() == "id" {
            continue;
        }
        write!(
            calls,
            "        \"{module_name}.patch_{dir_name}_{}\" -> {module_name}.patch{}{}(namespace = namespace, id = args.long(\"id\")",
            name.as_ref(),
            pascal(dir_name),
            pascal(name.as_ref())
        )?;
        match is_part("patch_", Some(name.as_ref())) {
            true => writeln!(calls, ", bytes = args.bytes(\"bytes\"))")?,
            false => writeln!(
                calls,
                ", {} = args.{}(\"{}\"))",
                camel(name.as_ref()),
                wire.arg(),
                name.as_ref()
            )?,
        }
    }
    writeln!(
        ops_out,
        "        \"{module_name}.{dir_name}\" -> ops.fold(0uL) {{ acc, op -> acc or when (op) {{"
    )?;
    for (op_name, _) in ops {
        let short = op_name
            .as_ref()
            .strip_prefix("OPS_")
            .ok_or("an ops constant without OPS_")?;
        writeln!(
            ops_out,
            "            \"{}\" -> {}Service.{}.{}",
            short.to_ascii_lowercase(),
            pascal(module_name),
            pascal(dir_name),
            op_name.as_ref()
        )?;
    }
    writeln!(
        ops_out,
        "            else -> error(\"no op $op on {module_name}.{dir_name}\")"
    )?;
    writeln!(ops_out, "        }} }}")?;
    Ok(())
}

pub fn bridge_dto<N: AsRef<str>>(
    calls: &mut impl std::io::Write,
    module_name: &str,
    dir_name: &str,
    fields: &[(N, Wire, u64, u64)],
    multipart: bool,
) -> Result<(), Failure> {
    write!(
        calls,
        "        \"{module_name}.{dir_name}\" -> {module_name}.{}(namespace = namespace",
        camel(dir_name)
    )?;
    bridge_args(calls, fields, false, false)?;
    if multipart {
        write!(calls, ", bytes = args.bytes(\"bytes\")")?;
    }
    writeln!(calls, ")")?;
    Ok(())
}

pub fn bridge_modules(
    dir: &std::path::Path,
    out: &mut impl std::io::Write,
    lead: &str,
    typed: bool,
) -> Result<(), Failure> {
    let mut path = dir.to_path_buf();
    path.push("UiBridge.modules.part");
    for line in std::io::BufRead::lines(std::io::BufReader::new(std::fs::File::open(&path)?)) {
        let module_name = line?;
        match typed {
            true => writeln!(out, "{lead}{module_name}: {}Service,", pascal(&module_name))?,
            false => writeln!(out, "{lead}{module_name},")?,
        }
    }
    Ok(())
}

pub fn bridge_close(dir: &std::path::Path, package: &str) -> Result<(), Failure> {
    let mut out = bridge_part(dir, "UiBridge.kt")?;
    writeln!(out, "package {package}\n")?;
    bridge_copy(dir, "UiBridge.imports.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[0])?;
    bridge_modules(dir, &mut out, "    ", true)?;
    write!(out, "{}", BRIDGE_PARTS[1])?;
    bridge_modules(dir, &mut out, "    ", false)?;
    write!(out, "{}", BRIDGE_PARTS[2])?;
    bridge_modules(dir, &mut out, "    private val ", true)?;
    write!(out, "{}", BRIDGE_PARTS[3])?;
    bridge_copy(dir, "UiBridge.calls.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[4])?;
    bridge_copy(dir, "UiBridge.refs.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[5])?;
    bridge_copy(dir, "UiBridge.sizes.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[6])?;
    bridge_copy(dir, "UiBridge.names.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[7])?;
    bridge_copy(dir, "UiBridge.ops.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[8])?;
    bridge_copy(dir, "UiBridge.consts.part", &mut out)?;
    write!(out, "{}", BRIDGE_PARTS[9])?;
    let mut modules = dir.to_path_buf();
    modules.push("UiBridge.modules.part");
    std::fs::remove_file(&modules)?;
    Ok(())
}
