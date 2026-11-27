use std::collections::{BTreeMap, HashSet};
use std::sync::RwLock;

use forge_foundation::sealed_product::{
    booster_template_registry, print_sheet_registry, BoosterGenerator, PaperCard, Rarity,
    SealedTemplate,
};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

static JUMPSTART_SETS: RwLock<Vec<JumpstartSet>> = RwLock::new(Vec::new());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JumpstartPackVariant {
    pub template_key: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JumpstartTheme {
    pub set_code: String,
    pub set_name: String,
    pub name: String,
    pub colors: Vec<String>,
    pub variant_count: usize,
    pub preview_card: Option<String>,
    pub preview_set_code: Option<String>,
    pub variants: Vec<JumpstartPackVariant>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JumpstartSet {
    pub code: String,
    pub name: String,
    pub themes: Vec<JumpstartTheme>,
}

#[derive(Debug, Clone)]
pub struct JumpstartOpenedPack {
    pub set_code: String,
    pub theme_name: String,
    pub variant_name: String,
    pub colors: Vec<String>,
    pub cards: Vec<PaperCard>,
}

#[derive(Debug, Clone)]
pub struct JumpstartBuiltDeck {
    pub name: String,
    pub packs: Vec<JumpstartOpenedPack>,
    pub cards: Vec<PaperCard>,
}

#[derive(Debug, Clone)]
pub struct JumpstartOpenResult {
    pub player: JumpstartBuiltDeck,
    pub opponents: Vec<JumpstartBuiltDeck>,
}

pub fn install_sets(sets: Vec<JumpstartSet>) {
    let mut guard = JUMPSTART_SETS.write().expect("jumpstart registry poisoned");
    *guard = sets;
}

pub fn list_sets() -> Vec<JumpstartSet> {
    JUMPSTART_SETS
        .read()
        .expect("jumpstart registry poisoned")
        .clone()
}

fn normalize_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_variant_suffix(display_name: &str) -> String {
    let trimmed = display_name.trim();
    if let Some((head, tail)) = trimmed.rsplit_once(' ') {
        if !head.is_empty() && !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            return head.trim().to_string();
        }
    }
    trimmed.to_string()
}

fn resolve_template(key: &str) -> Option<SealedTemplate> {
    let normalized = normalize_spaces(key);
    if let Some(tpl) = booster_template_registry::get(&normalized) {
        if template_has_cards(&tpl) {
            return Some(tpl);
        }
    }
    if let Some(sheet) = print_sheet_registry::get(&normalized) {
        if !sheet.is_empty() {
            let tpl = SealedTemplate::new(
                Some(normalized.clone()),
                vec![(format!("wholeSheet(\"{normalized}\")"), 1)],
            );
            return Some(tpl);
        }
    }
    None
}

fn template_has_cards(tpl: &SealedTemplate) -> bool {
    let mut rng = StdRng::seed_from_u64(0);
    !BoosterGenerator::get_booster_pack(tpl, &[], &mut rng).is_empty()
}

fn derive_colors_and_preview(cards: &[PaperCard]) -> (Vec<String>, Option<(String, String)>) {
    let mut has_w = false;
    let mut has_u = false;
    let mut has_b = false;
    let mut has_r = false;
    let mut has_g = false;

    for card in cards {
        match card.name.as_str() {
            "Plains" | "Snow-Covered Plains" => has_w = true,
            "Island" | "Snow-Covered Island" => has_u = true,
            "Swamp" | "Snow-Covered Swamp" => has_b = true,
            "Mountain" | "Snow-Covered Mountain" => has_r = true,
            "Forest" | "Snow-Covered Forest" => has_g = true,
            _ => {}
        }
        if card.colors.has_white() {
            has_w = true;
        }
        if card.colors.has_blue() {
            has_u = true;
        }
        if card.colors.has_black() {
            has_b = true;
        }
        if card.colors.has_red() {
            has_r = true;
        }
        if card.colors.has_green() {
            has_g = true;
        }
    }

    let mut colors = Vec::new();
    if has_w {
        colors.push("W".to_string());
    }
    if has_u {
        colors.push("U".to_string());
    }
    if has_b {
        colors.push("B".to_string());
    }
    if has_r {
        colors.push("R".to_string());
    }
    if has_g {
        colors.push("G".to_string());
    }

    let is_basic = |name: &str| {
        matches!(
            name,
            "Plains"
                | "Island"
                | "Swamp"
                | "Mountain"
                | "Forest"
                | "Wastes"
                | "Snow-Covered Plains"
                | "Snow-Covered Island"
                | "Snow-Covered Swamp"
                | "Snow-Covered Mountain"
                | "Snow-Covered Forest"
        )
    };

    let preview = cards
        .iter()
        .find(|c| matches!(c.rarity, Rarity::Mythic) && !is_basic(&c.name))
        .or_else(|| {
            cards
                .iter()
                .find(|c| matches!(c.rarity, Rarity::Rare) && !is_basic(&c.name))
        })
        .or_else(|| cards.iter().find(|c| !is_basic(&c.name)))
        .map(|c| (c.name.clone(), c.set_code.clone()));

    (colors, preview)
}

pub fn parse_jumpstart_sets(blocks_body: &str) -> Vec<JumpstartSet> {
    let mut sets = Vec::new();
    let mut sample_rng = StdRng::seed_from_u64(42);

    for raw_line in blocks_body.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let Some((name_part, after_name)) = line.split_once(',') else {
            continue;
        };
        let set_name = name_part.trim();
        if !set_name.to_ascii_lowercase().contains("jumpstart") {
            continue;
        }
        let Some((spec_part, rest)) = after_name.split_once(',') else {
            continue;
        };
        let set_code = spec_part
            .trim()
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        if set_code.is_empty() {
            continue;
        }

        let Some(choose_idx) = rest.find("Meta-Choose(") else {
            continue;
        };
        let after_choose = &rest[choose_idx + "Meta-Choose(".len()..];
        let Some(end_idx) = after_choose.rfind(')') else {
            continue;
        };
        let inner = &after_choose[..end_idx];

        let mut grouped: BTreeMap<String, Vec<JumpstartPackVariant>> = BTreeMap::new();
        for token in inner.split(';') {
            let token = token.trim();
            if !token.starts_with("S(") {
                continue;
            }
            let Some(close_paren) = token.find(')') else {
                continue;
            };
            let template_key = normalize_spaces(&token[2..close_paren]);
            let display_name = token[close_paren + 1..].trim().to_string();
            if template_key.is_empty() || display_name.is_empty() {
                continue;
            }
            if resolve_template(&template_key).is_none() {
                continue;
            }
            let theme_name = strip_variant_suffix(&display_name);
            grouped
                .entry(theme_name)
                .or_default()
                .push(JumpstartPackVariant {
                    template_key,
                    display_name,
                });
        }

        let mut themes = Vec::with_capacity(grouped.len());
        for (theme_name, variants) in grouped {
            let sample_cards = variants
                .first()
                .and_then(|v| resolve_template(&v.template_key))
                .map(|tpl| BoosterGenerator::get_booster_pack(&tpl, &[], &mut sample_rng))
                .unwrap_or_default();
            let (colors, preview) = derive_colors_and_preview(&sample_cards);
            let variant_count = variants.len();
            themes.push(JumpstartTheme {
                set_code: set_code.clone(),
                set_name: set_name.to_string(),
                name: theme_name,
                colors,
                variant_count,
                preview_card: preview.as_ref().map(|(n, _)| n.clone()),
                preview_set_code: preview.map(|(_, s)| s),
                variants,
            });
        }

        if !themes.is_empty() {
            sets.push(JumpstartSet {
                code: set_code,
                name: set_name.to_string(),
                themes,
            });
        }
    }

    sets.reverse();
    sets
}

fn collect_themes_for_set(set_code: &str) -> Result<Vec<JumpstartTheme>, String> {
    let sets = list_sets();
    if sets.is_empty() {
        return Err("Jumpstart catalog is not loaded".to_string());
    }
    if set_code.eq_ignore_ascii_case("ALL") {
        return Ok(sets.into_iter().flat_map(|s| s.themes).collect());
    }
    sets.into_iter()
        .find(|s| s.code.eq_ignore_ascii_case(set_code))
        .map(|s| s.themes)
        .ok_or_else(|| format!("unknown Jumpstart set: {set_code}"))
}

fn make_rng(seed: Option<u64>) -> StdRng {
    match seed {
        Some(s) => StdRng::seed_from_u64(s),
        None => StdRng::from_entropy(),
    }
}

fn pick_weighted_themes<R: Rng + ?Sized>(
    candidates: &[JumpstartTheme],
    exclude: &HashSet<String>,
    count: usize,
    rng: &mut R,
) -> Vec<JumpstartTheme> {
    let mut pool: Vec<&JumpstartTheme> = candidates
        .iter()
        .filter(|t| !exclude.contains(&t.name.to_ascii_lowercase()))
        .collect();
    let mut picked = Vec::with_capacity(count);

    while picked.len() < count && !pool.is_empty() {
        let total_weight: usize = pool.iter().map(|t| t.variant_count.max(1)).sum();
        if total_weight == 0 {
            break;
        }
        let mut roll = rng.gen_range(0..total_weight);
        let mut chosen_idx = 0;
        for (i, theme) in pool.iter().enumerate() {
            let w = theme.variant_count.max(1);
            if roll < w {
                chosen_idx = i;
                break;
            }
            roll -= w;
        }
        let chosen = pool.swap_remove(chosen_idx);
        picked.push(chosen.clone());
    }

    picked
}

fn theme_matches_filter(theme: &JumpstartTheme, filters: &HashSet<String>) -> bool {
    let name_key = theme.name.to_ascii_lowercase();
    let scoped_key = format!(
        "{}:{}",
        theme.set_code.to_ascii_lowercase(),
        theme.name.to_ascii_lowercase()
    );
    filters.contains(&name_key) || filters.contains(&scoped_key)
}

fn filter_candidates(
    candidates: Vec<JumpstartTheme>,
    allowed_themes: &[String],
) -> Vec<JumpstartTheme> {
    if allowed_themes.is_empty() {
        return candidates;
    }
    let allowed: HashSet<String> = allowed_themes
        .iter()
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    if allowed.is_empty() {
        return candidates;
    }
    candidates
        .into_iter()
        .filter(|t| theme_matches_filter(t, &allowed))
        .collect()
}

pub fn roll_offers(
    set_code: &str,
    exclude_themes: &[String],
    allowed_themes: &[String],
    count: usize,
    seed: Option<u64>,
) -> Result<Vec<JumpstartTheme>, String> {
    let candidates = filter_candidates(collect_themes_for_set(set_code)?, allowed_themes);
    let exclude: HashSet<String> = exclude_themes
        .iter()
        .map(|t| t.to_ascii_lowercase())
        .collect();
    let mut rng = make_rng(seed);
    Ok(pick_weighted_themes(&candidates, &exclude, count, &mut rng))
}

fn open_theme_pack<R: Rng + ?Sized>(
    theme: &JumpstartTheme,
    rng: &mut R,
) -> Result<JumpstartOpenedPack, String> {
    if theme.variants.is_empty() {
        return Err(format!("Jumpstart theme '{}' has no variants", theme.name));
    }
    let idx = rng.gen_range(0..theme.variants.len());
    let variant = &theme.variants[idx];
    let tpl = resolve_template(&variant.template_key).ok_or_else(|| {
        format!(
            "Jumpstart pack template '{}' not found",
            variant.template_key
        )
    })?;
    let cards = BoosterGenerator::get_booster_pack(&tpl, &[], rng);
    if cards.is_empty() {
        return Err(format!(
            "Jumpstart pack '{}' produced no cards",
            variant.template_key
        ));
    }
    Ok(JumpstartOpenedPack {
        set_code: theme.set_code.clone(),
        theme_name: theme.name.clone(),
        variant_name: variant.display_name.clone(),
        colors: theme.colors.clone(),
        cards,
    })
}

fn build_deck_from_packs(packs: Vec<JumpstartOpenedPack>) -> JumpstartBuiltDeck {
    let name = packs
        .iter()
        .map(|p| p.theme_name.as_str())
        .collect::<Vec<_>>()
        .join(" + ");
    let mut cards = Vec::new();
    for pack in &packs {
        cards.extend(pack.cards.clone());
    }
    JumpstartBuiltDeck { name, packs, cards }
}

pub fn open_packs(
    set_code: &str,
    selections: &[(String, String)],
    allowed_themes: &[String],
    opponent_count: usize,
    seed: Option<u64>,
) -> Result<JumpstartOpenResult, String> {
    if selections.is_empty() {
        return Err("at least one Jumpstart pack selection is required".to_string());
    }
    let mut rng = make_rng(seed);
    let mut player_packs = Vec::with_capacity(selections.len());

    for (pack_set, theme_name) in selections {
        let effective_set = if pack_set.is_empty() {
            set_code
        } else {
            pack_set.as_str()
        };
        let themes = collect_themes_for_set(effective_set)?;
        let theme = themes
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(theme_name))
            .ok_or_else(|| {
                format!("unknown Jumpstart theme '{theme_name}' in set '{effective_set}'")
            })?;
        player_packs.push(open_theme_pack(theme, &mut rng)?);
    }

    let player = build_deck_from_packs(player_packs);
    let restricted = filter_candidates(collect_themes_for_set(set_code)?, allowed_themes);
    let opponent_candidates = if restricted.len() >= 2 {
        restricted
    } else {
        collect_themes_for_set(set_code)?
    };
    let empty_exclude = HashSet::new();
    let mut opponents = Vec::with_capacity(opponent_count);

    for _ in 0..opponent_count {
        let opp_themes = pick_weighted_themes(&opponent_candidates, &empty_exclude, 2, &mut rng);
        let mut opp_packs = Vec::with_capacity(opp_themes.len());
        for theme in &opp_themes {
            opp_packs.push(open_theme_pack(theme, &mut rng)?);
        }
        opponents.push(build_deck_from_packs(opp_packs));
    }

    Ok(JumpstartOpenResult { player, opponents })
}
