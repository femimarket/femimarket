use zerocopy::{FromZeros, IntoBytes};

use crate::core::table::{Row, Stored, TableError};

// The IANA Language Subtag Registry as IANA publishes it: the BCP 47 file, every ISO language.
const REGISTRY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/lyrics/languages/language-subtag-registry"
);
// The Unicode CLDR 49 name files as CLDR publishes them (languages/CLDR_LICENSE.txt): one folder per CLDR locale, such
// as es or es-MX, each holding its names for languages, regions and scripts.
const CLDR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/lyrics/languages/cldr");

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Language64 {
    /// Its BCP 47 tag, zero padded: a language such as en or pcm, or one with its script or region such as es-MX.
    pub tag: [u8; 16], // Offset 0..16  (16 bytes)
    /// Unused.
    pub _pad: [u8; 48], // Offset 16..64 (48 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Language {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Language64, // Offset 0..64    (64 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 64..72   (8 bytes)
    /// Its BCP 47 tag, zero padded: a language such as en or pcm, or one with its script or region such as es-MX.
    pub tag: [u8; 16], // Offset 72..88   (16 bytes)
    /// Unused.
    pub _pad: [u8; 40], // Offset 88..128  (40 bytes)
    /// Its name in English, zero padded: Spanish, Spanish (Mexico).
    pub english: [u8; 64], // Offset 128..192 (64 bytes)
    /// Its name in itself, zero padded, empty when not known: español, español (México).
    pub own: [u8; 64], // Offset 192..256 (64 bytes)
}

impl Row for Language {
    type First64 = Language64;

    /// Zeroes the first 64 bytes, then copies the tag into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Language64::new_zeroed();
        self._64.tag = self.tag;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Language>() == 256);
const _: () = assert!(std::mem::offset_of!(Language, _64) == 0);

impl Stored for Language {
    const FILE: &'static str = "language";
    const FRESH: bool = false;
    type Needs<'a> = ();

    // On every start, the table gets each language it does not hold yet: every language in the BCP 47 file that is not
    // deprecated, then every CLDR locale that is one of those with a region or script, such as es-MX. Each is named in
    // English by CLDR's en files (else the BCP 47 file) and in itself by its own CLDR files, a locale's two parts joined
    // the CLDR way as "español (México)".
    fn after_open(rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        let registry = std::fs::read_to_string(REGISTRY).expect("could not read the BCP 47 file");
        let english_names: Vec<serde_json::Value> = ["languages", "territories", "scripts"]
            .iter()
            .map(|kind| {
                serde_json::from_str(
                    &std::fs::read_to_string(format!("{CLDR}/en/{kind}.json"))
                        .expect("could not read the CLDR en names"),
                )
                .expect("the CLDR en names are not JSON")
            })
            .collect();
        // Every language of the BCP 47 file, each record's fields as (name, value), the first of a name its value.
        let mut listed: Vec<(String, String, String)> = registry
            .split("%%\n")
            .skip(1)
            .map(|record| {
                record
                    .lines()
                    .filter(|field| !field.starts_with(' '))
                    .map(|field| field.split_once(": ").unwrap_or((field, "")))
                    .collect::<Vec<(&str, &str)>>()
            })
            .filter(|fields| {
                fields.contains(&("Type", "language"))
                    && !fields.iter().any(|field| {
                        field.0 == "Deprecated"
                            || (field.0 == "Subtag" && field.1.contains(".."))
                            || (field.0 == "Scope"
                                && ["special", "private-use", "collection"].contains(&field.1))
                    })
            })
            .map(|fields| {
                let tag = fields
                    .iter()
                    .find(|field| field.0 == "Subtag")
                    .map_or("", |field| field.1);
                let description = fields
                    .iter()
                    .find(|field| field.0 == "Description")
                    .map_or("", |field| field.1);
                let english = english_names[0]
                    .pointer(&format!("/main/en/localeDisplayNames/languages/{tag}"))
                    .and_then(|name| name.as_str())
                    .unwrap_or(description);
                let own_names: serde_json::Value =
                    std::fs::read_to_string(format!("{CLDR}/{tag}/languages.json"))
                        .ok()
                        .and_then(|text| serde_json::from_str(&text).ok())
                        .unwrap_or_default();
                let own = own_names
                    .pointer(&format!("/main/{tag}/localeDisplayNames/languages/{tag}"))
                    .and_then(|name| name.as_str())
                    .unwrap_or("");
                (tag.to_string(), english.to_string(), own.to_string())
            })
            .collect();
        let mut locales: Vec<String> = std::fs::read_dir(CLDR)
            .expect("could not read the CLDR folder")
            .map(|entry| {
                entry
                    .expect("could not read a CLDR folder")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        locales.sort();
        // Every CLDR locale of a listed language whose every part after it is a region or a script.
        let regional: Vec<(String, String, String)> = locales
            .iter()
            .filter_map(|locale| {
                let parts: Vec<&str> = locale.split('-').collect();
                // A region is two capitals or three digits, a script a capital and three small letters: 1 and 2, as
                // the places of territories and scripts in the name files; anything else 0.
                let kinds: Vec<usize> = parts[1..]
                    .iter()
                    .map(|part| {
                        let shape: String = part
                            .chars()
                            .map(|letter| match letter {
                                'A'..='Z' => 'A',
                                'a'..='z' => 'a',
                                '0'..='9' => '9',
                                _ => '-',
                            })
                            .collect();
                        match shape.as_str() {
                            "AA" | "999" => 1,
                            "Aaaa" => 2,
                            _ => 0,
                        }
                    })
                    .collect();
                if kinds.is_empty()
                    || kinds.contains(&0)
                    || !listed.iter().any(|row| row.0 == parts[0])
                {
                    return None;
                }
                let own_names: Vec<serde_json::Value> = ["languages", "territories", "scripts"]
                    .iter()
                    .map(|kind| {
                        std::fs::read_to_string(format!("{CLDR}/{locale}/{kind}.json"))
                            .ok()
                            .and_then(|text| serde_json::from_str(&text).ok())
                            .unwrap_or_default()
                    })
                    .collect();
                let names = ["languages", "territories", "scripts"];
                let english_parts: Vec<&str> = parts[1..]
                    .iter()
                    .zip(&kinds)
                    .map(|(part, kind)| {
                        english_names[*kind]
                            .pointer(&format!(
                                "/main/en/localeDisplayNames/{}/{part}",
                                names[*kind]
                            ))
                            .and_then(|name| name.as_str())
                            .unwrap_or(part)
                    })
                    .collect();
                let own_parts: Vec<&str> = parts[1..]
                    .iter()
                    .zip(&kinds)
                    .map(|(part, kind)| {
                        own_names[*kind]
                            .pointer(&format!(
                                "/main/{locale}/localeDisplayNames/{}/{part}",
                                names[*kind]
                            ))
                            .and_then(|name| name.as_str())
                            .unwrap_or("")
                    })
                    .collect();
                let base = english_names[0]
                    .pointer(&format!(
                        "/main/en/localeDisplayNames/languages/{}",
                        parts[0]
                    ))
                    .and_then(|name| name.as_str())
                    .unwrap_or(parts[0]);
                let own_base = own_names[0]
                    .pointer(&format!(
                        "/main/{locale}/localeDisplayNames/languages/{}",
                        parts[0]
                    ))
                    .and_then(|name| name.as_str())
                    .unwrap_or("");
                let own = if own_base.is_empty() || own_parts.contains(&"") {
                    String::new()
                } else {
                    format!("{own_base} ({})", own_parts.join(", "))
                };
                Some((
                    locale.clone(),
                    format!("{base} ({})", english_parts.join(", ")),
                    own,
                ))
            })
            .collect();
        listed.extend(regional);
        // The rows in use come first; the first all-zero row is the first free one.
        let mut count = rows.partition_point(|row| row.as_bytes().iter().any(|byte| *byte != 0));
        let held: Vec<String> = rows[..count]
            .iter()
            .map(|row| {
                std::str::from_utf8(&row.tag)
                    .unwrap_or("")
                    .trim_end_matches('\0')
                    .to_string()
            })
            .collect();
        // By English name, so the table reads in that order.
        listed.sort_by_cached_key(|row| row.1.to_lowercase());
        for (tag, english, own) in listed.iter().filter(|row| !held.contains(&row.0)) {
            // A name longer than its 64 bytes keeps its first 63, cut where a letter ends.
            let english_end = english.floor_char_boundary(63);
            let own_end = own.floor_char_boundary(63);
            let language = rows.get_mut(count).ok_or(TableError::Full(count))?;
            language.id = count as u64 + 1;
            language.tag[..tag.len()].copy_from_slice(tag.as_bytes());
            language.english[..english_end].copy_from_slice(&english.as_bytes()[..english_end]);
            language.own[..own_end].copy_from_slice(&own.as_bytes()[..own_end]);
            count += 1;
        }
        Ok(())
    }
}
