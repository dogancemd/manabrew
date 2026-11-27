use forge_foundation::edition::{EditionEntry, EditionsRegistry};
use forge_foundation::sealed_product::{
    booster_template_registry, print_sheet_registry, PaperCard, Rarity,
};

const BOOSTER_TEMPLATES_FILE: &str = "boosters-special";
const PRINT_SHEETS_FILE: &str = "printsheets";
const BLOCKS_FILE: &str = "blocks";

#[derive(Debug, Default)]
pub struct BootstrapReport {
    pub editions_loaded: usize,
    pub editions_failed: usize,
    pub booster_templates_loaded: bool,
    pub print_sheets_loaded: usize,
    pub jumpstart_sets_loaded: usize,
}

fn resolve_sheet_card<F>(
    registry: &EditionsRegistry,
    paper_card_for: &F,
    name: &str,
    set_code: Option<&str>,
    art_or_num: Option<&str>,
) -> PaperCard
where
    F: Fn(&str, &EditionEntry) -> PaperCard,
{
    if let Some(code) = set_code {
        if let Some(edition) = registry.get(code) {
            let mut matches = edition
                .cards
                .iter()
                .filter(|e| e.name.eq_ignore_ascii_case(name));
            let matched = if let Some(hint) = art_or_num {
                let all: Vec<&EditionEntry> = matches.collect();
                all.iter()
                    .copied()
                    .find(|e| e.collector_number.eq_ignore_ascii_case(hint))
                    .or_else(|| {
                        hint.parse::<usize>()
                            .ok()
                            .and_then(|idx| idx.checked_sub(1))
                            .and_then(|i| all.get(i).copied())
                    })
                    .or_else(|| all.first().copied())
            } else {
                matches.next()
            };
            if let Some(entry) = matched {
                return paper_card_for(&edition.code, entry);
            }
        }
    }

    let fallback_code = set_code.unwrap_or("");
    let synthetic = EditionEntry {
        name: name.to_string(),
        collector_number: art_or_num.unwrap_or("").to_string(),
        rarity: Rarity::Common,
        artist: None,
    };
    paper_card_for(fallback_code, &synthetic)
}

pub fn build_registry<'a, F>(
    editions: impl IntoIterator<Item = (&'a str, &'a str)>,
    block_data: impl IntoIterator<Item = (&'a str, &'a str)>,
    paper_card_for: F,
) -> (EditionsRegistry, BootstrapReport)
where
    F: Fn(&str, &EditionEntry) -> PaperCard,
{
    let mut registry = EditionsRegistry::new();
    let mut report = BootstrapReport::default();

    for (_name, raw) in editions {
        let code = registry.ingest_file(raw);
        if code.is_empty() {
            report.editions_failed += 1;
        } else {
            report.editions_loaded += 1;
        }
    }

    registry.install_print_sheets(&paper_card_for);

    let block_entries: Vec<(&str, &str)> = block_data.into_iter().collect();

    if let Some((_, raw)) = block_entries
        .iter()
        .find(|(name, _)| *name == PRINT_SHEETS_FILE)
    {
        let sheets = print_sheet_registry::parse_print_sheets(raw, |name, set_code, art_or_num| {
            resolve_sheet_card(&registry, &paper_card_for, name, set_code, art_or_num)
        });
        report.print_sheets_loaded = sheets.len();
        print_sheet_registry::register_all(sheets);
    }

    if let Some((_, raw)) = block_entries
        .iter()
        .find(|(name, _)| *name == BOOSTER_TEMPLATES_FILE)
    {
        booster_template_registry::install(booster_template_registry::parse_boosters_special(raw));
        report.booster_templates_loaded = true;
    }

    if let Some((_, raw)) = block_entries.iter().find(|(name, _)| *name == BLOCKS_FILE) {
        let sets = crate::jumpstart::parse_jumpstart_sets(raw);
        report.jumpstart_sets_loaded = sets.len();
        crate::jumpstart::install_sets(sets);
    }

    (registry, report)
}
