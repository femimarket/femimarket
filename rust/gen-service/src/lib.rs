use quote::{format_ident, quote};
use ra_ap_hir as hir;

pub type Failure = Box<dyn std::error::Error>;

pub const OPS: [(&str, u8); 6] = [("OP_NONE", 0), ("OP_EQ", 1), ("OP_GT", 2), ("OP_GTE", 3), ("OP_LT", 4), ("OP_LTE", 5)];

pub const TEXT_OPS: [(&str, u8); 2] = [("OP_STARTS_WITH", 6), ("OP_CONTAINS", 7)];

pub type Layout = Result<(u64, u64, Vec<(String, u64)>), String>;

pub fn layouts(crate_dir: &str, conf_module: &str) -> Result<Vec<(String, String, Layout)>, Failure> {
    let load_config = ra_ap_load_cargo::LoadCargoConfig {
        load_out_dirs_from_check: false,
        with_proc_macro_server: ra_ap_load_cargo::ProcMacroServerChoice::None,
        prefill_caches: false,
        num_worker_threads: 1,
        proc_macro_processes: 0,
    };
    let (db, _vfs, _proc_macro) = ra_ap_load_cargo::load_workspace_at(std::path::Path::new(crate_dir), &ra_ap_project_model::CargoConfig::default(), &load_config, &|progress| println!("{progress}"))?;
    hir::attach_db(&db, || {
        let conf = hir::Crate::all(&db)
            .into_iter()
            .filter(|krate| krate.origin(&db).is_local())
            .flat_map(|krate| krate.root_module(&db).children(&db))
            .find(|module| module.name(&db).is_some_and(|name| name.as_str() == conf_module))
            .ok_or(format!("no crate in {crate_dir} declares a {conf_module} module"))?;
        let mut out = Vec::new();
        let mut modules = vec![conf];
        while let Some(module) = modules.pop() {
            for def in module.declarations(&db) {
                let hir::ModuleDef::Adt(hir::Adt::Struct(record)) = def else { continue };
                let module_name = match module.name(&db) {
                    Some(name) => name.as_str().to_string(),
                    None => String::new(),
                };
                let measured = hir::Adt::Struct(record)
                    .layout(&db)
                    .map_err(|error| format!("{} has no layout: {error:?}", record.name(&db).as_str()))
                    .and_then(|layout| {
                        let mut field_sizes = Vec::new();
                        for field in record.fields(&db) {
                            let field_layout = field.layout(&db).map_err(|error| format!("{}.{} has no layout: {error:?}", record.name(&db).as_str(), field.name(&db).as_str()))?;
                            field_sizes.push((field.name(&db).as_str().to_string(), field_layout.size()));
                        }
                        Ok((layout.size(), layout.align(), field_sizes))
                    });
                out.push((module_name, record.name(&db).as_str().to_string(), measured));
            }
            modules.extend(module.children(&db));
        }
        Ok(out)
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
    snake.split('_').map(|word| {
        let mut characters = word.chars();
        match characters.next() {
            Some(first) => first.to_ascii_uppercase().to_string() + characters.as_str(),
            None => String::new(),
        }
    }).collect()
}

pub fn plural(words: &str) -> String {
    if words.ends_with("ss") || words.ends_with("sh") || words.ends_with("ch") || words.ends_with('x') {
        format!("{words}es")
    } else if words.ends_with('s') {
        words.to_string()
    } else if words.ends_with('y') && !words.ends_with("ay") && !words.ends_with("ey") && !words.ends_with("oy") && !words.ends_with("uy") {
        format!("{}ies", &words[..words.len() - 1])
    } else {
        format!("{words}s")
    }
}

pub fn is_text(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Array(array) => matches!(&*array.elem, syn::Type::Path(path) if path.path.is_ident("u8")),
        _ => false,
    }
}

pub fn is_record(record: &syn::ItemStruct) -> bool {
    record.attrs.iter().any(|attr| attr.path().is_ident("repr") && has_ident(quote! { #attr }, "align"))
}

pub fn included_files(tokens: proc_macro2::TokenStream, out: &mut Vec<String>) -> Result<(), Failure> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    for (index, tree) in trees.iter().enumerate() {
        match (tree, trees.get(index + 1), trees.get(index + 2)) {
            (proc_macro2::TokenTree::Ident(name), Some(proc_macro2::TokenTree::Punct(bang)), Some(proc_macro2::TokenTree::Group(group)))
            if (name == "include_str" || name == "include_bytes") && bang.as_char() == '!' =>
                {
                    out.push(syn::parse2::<syn::LitStr>(group.stream())?.value());
                }
            (proc_macro2::TokenTree::Group(group), ..) => included_files(group.stream(), out)?,
            _ => {}
        }
    }
    Ok(())
}

pub fn write_code(src: &std::path::Path, conf_dir: &std::path::Path, out: &str, path: &[String], items: &[syn::Item], records: &[(String, String, String)], names: (&str, &str, &str)) -> Result<(), Failure> {
    let relative = path.join("/");
    let mut files = Vec::new();
    let mut file_items = Vec::new();
    for item in items {
        match item {
            syn::Item::Mod(syn::ItemMod { attrs, vis, ident, content: Some((_, child_items)), .. }) => {
                let mut child_path = path.to_vec();
                child_path.push(ident.to_string());
                write_code(src, conf_dir, out, &child_path, child_items, records, names)?;
                file_items.push(syn::parse2::<syn::Item>(quote! { #(#attrs)* #vis mod #ident; })?);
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
                        syn::parse2::<syn::Item>(crate_paths(quote! { #moved }, path, records, names)?)?,
                    ],
                ));
                file_items.push(syn::parse2::<syn::Item>(quote! { #vis mod #ident; })?);
                file_items.push(syn::parse2::<syn::Item>(quote! { #vis use self::#ident::#ident; })?);
            }
            item => file_items.push(syn::parse2::<syn::Item>(crate_paths(quote! { #item }, path, records, names)?)?),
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
            println!("{} included", std::path::Path::new(&target).with_file_name(&file).display());
        }
        std::fs::write(&written, prettyplease::unparse(&syn::File { shebang: None, attrs: Vec::new(), items: file_items }))?;
        println!("{target} code, {}", match src.join(&target).exists() {
            true => "overwrites the repo file",
            false => "new",
        });
    }
    Ok(())
}

pub fn write_entity_mod(src: &std::path::Path, out: &str, module_name: &str, declarations: &[syn::Item]) -> Result<(), Failure> {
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
                let syn::Item::Mod(module) = declaration else { continue };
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
        false => prettyplease::unparse(&syn::File { shebang: None, attrs: Vec::new(), items: declarations.to_vec() }),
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

pub fn flatten_use(tree: &syn::UseTree, prefix: proc_macro2::TokenStream, out: &mut Vec<(proc_macro2::TokenStream, String)>) {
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
        syn::UseTree::Group(group) => group.items.iter().for_each(|tree| flatten_use(tree, prefix.clone(), out)),
        syn::UseTree::Glob(_) => {}
    }
}

pub fn rewrite_self(tokens: proc_macro2::TokenStream, full: &syn::Ident) -> proc_macro2::TokenStream {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut index = 0;
    while index < trees.len() {
        match (&trees[index], trees.get(index + 1), trees.get(index + 2), trees.get(index + 3)) {
            (proc_macro2::TokenTree::Ident(self_ident), Some(proc_macro2::TokenTree::Punct(first)), Some(proc_macro2::TokenTree::Punct(second)), Some(proc_macro2::TokenTree::Ident(name)))
            if self_ident == "Self" && first.as_char() == ':' && second.as_char() == ':' && name.to_string().starts_with("handle_") =>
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
                let mut rewritten = proc_macro2::Group::new(group.delimiter(), rewrite_self(group.stream(), full));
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
        true => snake_name.strip_suffix("_dto").ok_or(format!("conf {module_name}::{struct_name} ends in Dto but its snake name has no _dto"))?,
    };
    Ok(endpoint_name
        .strip_prefix(&format!("{module_name}_"))
        .ok_or(format!("conf {module_name}::{struct_name} does not start with {}", pascal(module_name)))?
        .to_string())
}

pub fn crate_paths(tokens: proc_macro2::TokenStream, conf_path: &[String], records: &[(String, String, String)], (conf_module, db_module, kind_module): (&str, &str, &str)) -> Result<proc_macro2::TokenStream, Failure> {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    let path_sep = |at: usize| {
        matches!((trees.get(at), trees.get(at + 1)), (Some(proc_macro2::TokenTree::Punct(first)), Some(proc_macro2::TokenTree::Punct(second))) if first.as_char() == ':' && second.as_char() == ':')
    };
    let mut out = Vec::new();
    let mut index = 0;
    while index < trees.len() {
        let handle_call = match (&trees[index], trees.get(index + 3)) {
            (proc_macro2::TokenTree::Ident(record), Some(proc_macro2::TokenTree::Ident(handler)))
            if !(index >= 2 && path_sep(index - 2)) && path_sep(index + 1) && handler.to_string().starts_with("handle_") =>
                {
                    records.iter().find(|(_, name, _)| record == name).map(|(module, _, dir)| (module, dir, handler.to_string()))
                }
            _ => None,
        };
        if let Some((module, dir, handler)) = handle_call {
            let (module, dir, handler) = (format_ident!("{}", module), format_ident!("{}", dir), format_ident!("{}", &handler["handle_".len()..]));
            out.extend(quote! { crate::#module::#dir::handle::#handler });
            index += 4;
            continue;
        }
        match &trees[index] {
            proc_macro2::TokenTree::Ident(ident)
            if (ident == "super" && path_sep(index + 1))
                || (ident == "crate" && path_sep(index + 1) && matches!(trees.get(index + 3), Some(proc_macro2::TokenTree::Ident(conf)) if conf == conf_module) && path_sep(index + 4)) =>
                {
                let from_crate = ident == "crate";
                let mut supers = 0;
                let mut at = match from_crate {
                    true => index + 6,
                    false => index,
                };
                while matches!(trees.get(at), Some(proc_macro2::TokenTree::Ident(ident)) if ident == "super") && path_sep(at + 1) {
                    supers += 1;
                    at += 3;
                }
                let mut segments = Vec::new();
                while let Some(proc_macro2::TokenTree::Ident(ident)) = trees.get(at) {
                    segments.push(ident.to_string());
                    at += 1;
                    if !(path_sep(at) && matches!(trees.get(at + 2), Some(proc_macro2::TokenTree::Ident(_)))) {
                        break;
                    }
                    at += 2;
                }
                let at_conf = from_crate || supers == conf_path.len() + 1;
                let mut absolute = match (at_conf, conf_path.len().checked_sub(supers)) {
                    (false, Some(kept)) => [conf_path[..kept].to_vec(), segments].concat(),
                    (true, _) if segments.first().is_some_and(|first| first == db_module) => segments[1..].to_vec(),
                    (true, _) if segments.first().is_some_and(|first| first == kind_module) => {
                        let kind_const = segments.get(1).ok_or(format!("conf path {}::{kind_module} names no kind", conf_path.join("::")))?;
                        let (module, _, dir) = records
                            .iter()
                            .find(|(_, name, _)| format!("KIND_{}", snake(name).to_uppercase()) == *kind_const)
                            .ok_or(format!("conf {kind_const} belongs to no record"))?;
                        [vec![module.clone(), dir.clone()], segments[1..].to_vec()].concat()
                    }
                    _ => return Err(format!("conf path in {} leads to {}, outside {db_module} and {kind_module}", conf_path.join("::"), segments.join("::")).into()),
                };
                if let Some((_, _, dir)) = records.iter().find(|(module, name, _)| absolute.len() >= 2 && *module == absolute[0] && *name == absolute[1]) {
                    absolute.insert(1, dir.clone());
                }
                let segments = absolute.iter().map(|segment| format_ident!("{}", segment));
                out.extend(quote! { crate #(:: #segments)* });
                index = at;
            }
            proc_macro2::TokenTree::Group(group) => {
                let mut rewritten = proc_macro2::Group::new(group.delimiter(), crate_paths(group.stream(), conf_path, records, (conf_module, db_module, kind_module))?);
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
        syn::Type::Path(path) => path.path.segments.last().map(|segment| segment.ident.to_string()).into_iter().collect(),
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
            let trait_name = item.trait_.iter().flat_map(|(_, path, _)| path.segments.last()).map(|segment| segment.ident.to_string()).collect::<String>();
            Some(format!("impl {trait_name} for {}", last_ident(&item.self_ty)))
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
            if paths.iter().all(|(_, leaf)| imported.iter().any(|(_, imported_leaf)| imported_leaf == leaf)) {
                continue;
            }
            let after_uses = merged.iter().rposition(|item| matches!(item, syn::Item::Use(_))).map_or(0, |position| position + 1);
            imported.extend(paths);
            merged.insert(after_uses, conf_item);
            continue;
        }
        let key = item_key(&conf_item);
        match merged.iter().position(|item| key.is_some() && item_key(item) == key) {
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
            syn::Item::Mod(syn::ItemMod { content: Some((_, child_items)), .. }) => conf_traits(child_items, out),
            _ => {}
        }
    }
}

pub fn unparse_overridden(tokens: proc_macro2::TokenStream, prefix: &str, overrides: &[syn::ImplItemFn], conf_uses: &[syn::ItemUse], conf_consts: &[syn::ItemConst], full: &syn::Ident, traits: &[(String, Vec<String>)]) -> Result<String, Failure> {
    let mut file = syn::parse2::<syn::File>(tokens)?;
    let mut carried_consts = Vec::new();
    let mut imported = Vec::new();
    for item in &file.items {
        if let syn::Item::Use(item_use) = item {
            flatten_use(&item_use.tree, quote! {}, &mut imported);
        }
    }
    let imported = imported.into_iter().map(|(_, leaf)| leaf).collect::<Vec<_>>();
    let mut added: Vec<(proc_macro2::TokenStream, String)> = Vec::new();
    for item in file.items.iter_mut() {
        let syn::Item::Fn(function) = item else { continue };
        let Some(replacement) = overrides.iter().find(|replacement| replacement.sig.ident == format!("{prefix}{}", function.sig.ident)) else { continue };
        let replacement_sig = &replacement.sig;
        let mut sig = syn::parse2::<syn::Signature>(rewrite_self(quote! { #replacement_sig }, full))?;
        sig.ident = function.sig.ident.clone();
        let replacement_block = &replacement.block;
        let block = syn::parse2::<syn::Block>(rewrite_self(quote! { #replacement_block }, full))?;
        let used = quote! { #sig #block };
        for conf_use in conf_uses {
            let mut paths = Vec::new();
            flatten_use(&conf_use.tree, quote! {}, &mut paths);
            for (path, leaf) in paths {
                let trait_called = traits.iter().any(|(name, methods)| *name == leaf && methods.iter().any(|method| has_ident(used.clone(), method)));
                if (has_ident(used.clone(), &leaf) || trait_called) && !imported.contains(&leaf) && !added.iter().any(|(_, added_leaf)| *added_leaf == leaf) {
                    added.push((path, leaf));
                }
            }
        }
        for conf_const in conf_consts {
            if has_ident(used.clone(), &conf_const.ident.to_string()) && !carried_consts.iter().any(|carried: &syn::ItemConst| carried.ident == conf_const.ident) {
                carried_consts.push(conf_const.clone());
            }
        }
        *function = syn::ItemFn { attrs: replacement.attrs.clone(), vis: function.vis.clone(), sig, block: Box::new(block) };
    }
    for replacement in overrides.iter().filter(|replacement| replacement.sig.ident.to_string().starts_with(prefix)) {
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