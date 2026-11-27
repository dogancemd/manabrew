use forge_foundation::sealed_product::PaperCard;
use forge_limited::{CubeImporter, ThemedChaosDraft, CONSPIRACY_HOOKS};
use manabrew_protocol::deck_dto::DeckCardIdentity;
use tauri::State;

use crate::card_db::card_name_known;
use crate::limited_bootstrap;
use crate::limited_dto::{
    identity_to_paper_card, BoosterDraftSetupDto, ChaosThemeDto, ConspiracyHookDto,
    CubeImportRequestDto, CubeImportResultDto, DraftStateDto, EditionInfoDto,
    GauntletMatchDecksDto, GauntletOutcomeDto, GauntletStateDto, MpDraftHumanSeatDto,
    SealedPoolDto, SealedSetupDto, SealedTemplateMetadataDto, WinstonSetupDto, WinstonStateDto,
};
use crate::limited_manager::LimitedManager;

#[tauri::command]
pub async fn limited_get_edition_info(set_code: String) -> Option<EditionInfoDto> {
    limited_bootstrap::edition_info(&set_code)
}

/// same shape `limited_start_sealed` / `limited_start_booster_draft` expect
#[tauri::command]
pub async fn limited_get_set_pool(set_code: String) -> Result<Vec<DeckCardIdentity>, String> {
    let edition = limited_bootstrap::editions()
        .get(&set_code)
        .ok_or_else(|| format!("unknown set: {set_code}"))?;
    let pool: Vec<DeckCardIdentity> = edition
        .cards
        .iter()
        .map(|entry| DeckCardIdentity {
            id: String::new(),
            oracle_id: None,
            token_script: None,
            name: entry.name.clone(),
            set_code: edition.code.clone(),
            card_number: entry.collector_number.clone(),
            foil: None,
            cosmetics: None,
        })
        .collect();
    Ok(pool)
}

#[tauri::command]
pub async fn limited_start_sealed(
    lm: State<'_, LimitedManager>,
    setup: SealedSetupDto,
) -> Result<SealedPoolDto, String> {
    let card_pool = filter_playable(&setup.pool);
    if card_pool.is_empty() {
        return Err(empty_pool_error(setup.pool.len()));
    }
    lm.start_sealed(&setup, card_pool)
}

#[tauri::command]
pub async fn limited_get_sealed_pool(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<SealedPoolDto, String> {
    lm.get_sealed_pool(&session_id)
        .ok_or_else(|| format!("no sealed session for id {session_id}"))
}

#[tauri::command]
pub async fn limited_start_booster_draft(
    lm: State<'_, LimitedManager>,
    setup: BoosterDraftSetupDto,
) -> Result<DraftStateDto, String> {
    let card_pool = filter_playable(&setup.pool);
    if card_pool.is_empty() {
        return Err(empty_pool_error(setup.pool.len()));
    }
    lm.start_booster_draft(&setup, card_pool)
}

#[tauri::command]
pub async fn limited_pick_card(
    lm: State<'_, LimitedManager>,
    session_id: String,
    card_id: String,
) -> Result<DraftStateDto, String> {
    lm.submit_human_pick(&session_id, &card_id)
}

#[tauri::command]
pub async fn limited_get_draft_state(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<DraftStateDto, String> {
    lm.get_draft_state(&session_id)
        .ok_or_else(|| format!("no draft session for id {session_id}"))
}

#[tauri::command]
pub async fn limited_undo_pick(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<DraftStateDto, String> {
    lm.undo_pick(&session_id)
}

#[tauri::command]
pub async fn limited_start_multiplayer_draft(
    lm: State<'_, LimitedManager>,
    setup: BoosterDraftSetupDto,
    humans: Vec<MpDraftHumanSeatDto>,
) -> Result<DraftStateDto, String> {
    let card_pool = filter_playable(&setup.pool);
    if card_pool.is_empty() {
        return Err(empty_pool_error(setup.pool.len()));
    }
    let humans = humans
        .into_iter()
        .map(|h| (h.seat as usize, h.name))
        .collect();
    lm.start_multiplayer_draft(&setup, card_pool, humans)
}

#[tauri::command]
pub async fn limited_submit_pick(
    lm: State<'_, LimitedManager>,
    session_id: String,
    seat_idx: u32,
    card_id: String,
) -> Result<DraftStateDto, String> {
    lm.submit_pick_for_seat(&session_id, seat_idx as usize, &card_id)
}

#[tauri::command]
pub async fn limited_get_seat_state(
    lm: State<'_, LimitedManager>,
    session_id: String,
    seat_idx: u32,
) -> Result<DraftStateDto, String> {
    lm.get_seat_state(&session_id, seat_idx as usize)
        .ok_or_else(|| format!("no draft session for id {session_id}"))
}

#[tauri::command]
pub async fn limited_start_winston(
    lm: State<'_, LimitedManager>,
    setup: WinstonSetupDto,
) -> Result<WinstonStateDto, String> {
    let card_pool = filter_playable(&setup.pool);
    if card_pool.is_empty() {
        return Err(empty_pool_error(setup.pool.len()));
    }
    lm.start_winston(&setup, card_pool)
}

#[tauri::command]
pub async fn limited_winston_take(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<WinstonStateDto, String> {
    lm.winston_take(&session_id)
}

#[tauri::command]
pub async fn limited_winston_pass(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<WinstonStateDto, String> {
    lm.winston_pass(&session_id)
}

#[tauri::command]
pub async fn limited_get_winston_state(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<WinstonStateDto, String> {
    lm.get_winston_state(&session_id)
        .ok_or_else(|| format!("no winston session for id {session_id}"))
}

#[tauri::command]
pub async fn limited_cubecobra_url(cube_id_or_url: String) -> Result<String, String> {
    let importer = CubeImporter::new(&cube_id_or_url)?;
    importer.cubecobra_download_url()
}

#[tauri::command]
pub async fn limited_import_cube(
    request: CubeImportRequestDto,
    body: String,
) -> Result<CubeImportResultDto, String> {
    let importer = CubeImporter::new(&request.cube_id_or_url)?;
    let cube = importer.parse(&body)?;
    let card_count: u32 = cube.cards.iter().map(|c| c.count).sum();
    let mut pool: Vec<DeckCardIdentity> = Vec::with_capacity(card_count as usize);
    for entry in &cube.cards {
        for _ in 0..entry.count {
            pool.push(DeckCardIdentity {
                id: String::new(),
                oracle_id: None,
                token_script: None,
                name: entry.name.clone(),
                set_code: entry.set_code.clone().unwrap_or_default(),
                card_number: entry.collector_number.clone().unwrap_or_default(),
                foil: None,
                cosmetics: None,
            });
        }
    }
    let playable_card_count = pool
        .iter()
        .filter(|card| card_name_known(&card.name))
        .count() as u32;
    Ok(CubeImportResultDto {
        cube_id: importer.cube_id,
        name: cube.name,
        card_count,
        num_packs: cube.num_packs,
        singleton: cube.singleton,
        pool,
        playable_card_count,
        rejected_card_count: card_count.saturating_sub(playable_card_count),
    })
}

#[tauri::command]
pub async fn limited_start_gauntlet_from_sealed(
    lm: State<'_, LimitedManager>,
    session_id: String,
    rounds: u32,
    main: Vec<DeckCardIdentity>,
    sideboard: Vec<DeckCardIdentity>,
) -> Result<GauntletStateDto, String> {
    lm.start_gauntlet_from_sealed(&session_id, rounds, main, sideboard)
}

#[tauri::command]
pub async fn limited_start_gauntlet_from_draft(
    lm: State<'_, LimitedManager>,
    session_id: String,
    rounds: u32,
    main: Vec<DeckCardIdentity>,
    sideboard: Vec<DeckCardIdentity>,
) -> Result<GauntletStateDto, String> {
    lm.start_gauntlet_from_draft(&session_id, rounds, main, sideboard)
}

#[tauri::command]
pub async fn limited_get_draft_ai_decks(
    lm: State<'_, LimitedManager>,
    session_id: String,
) -> Result<Vec<crate::limited_dto::DraftAiDeckDto>, String> {
    lm.get_draft_ai_decks(&session_id)
}

#[tauri::command]
pub async fn limited_record_gauntlet_outcome(
    lm: State<'_, LimitedManager>,
    gauntlet_id: String,
    won_game: bool,
    match_over: bool,
    match_won: bool,
) -> Result<GauntletOutcomeDto, String> {
    lm.record_gauntlet_outcome(&gauntlet_id, won_game, match_over, match_won)
}

#[tauri::command]
pub async fn limited_advance_gauntlet_round(
    lm: State<'_, LimitedManager>,
    gauntlet_id: String,
) -> Result<GauntletStateDto, String> {
    lm.advance_gauntlet_round(&gauntlet_id)
}

#[tauri::command]
pub async fn limited_get_gauntlet_match_decks(
    lm: State<'_, LimitedManager>,
    gauntlet_id: String,
) -> Result<GauntletMatchDecksDto, String> {
    lm.get_gauntlet_match_decks(&gauntlet_id)
        .ok_or_else(|| format!("no gauntlet for id {gauntlet_id}"))
}

#[tauri::command]
pub async fn limited_update_gauntlet_human_deck(
    lm: State<'_, LimitedManager>,
    gauntlet_id: String,
    main: Vec<DeckCardIdentity>,
    sideboard: Vec<DeckCardIdentity>,
) -> Result<GauntletStateDto, String> {
    lm.update_gauntlet_human_deck(&gauntlet_id, main, sideboard)
}

#[tauri::command]
pub async fn limited_get_gauntlet_state(
    lm: State<'_, LimitedManager>,
    gauntlet_id: String,
) -> Result<GauntletStateDto, String> {
    lm.get_gauntlet_state(&gauntlet_id)
        .ok_or_else(|| format!("no gauntlet for id {gauntlet_id}"))
}

#[tauri::command]
pub async fn limited_drop_session(
    lm: State<'_, LimitedManager>,
    kind: String,
    session_id: String,
) -> Result<bool, String> {
    Ok(match kind.as_str() {
        "sealed" => lm.drop_sealed_session(&session_id),
        "draft" => lm.drop_draft_session(&session_id),
        "winston" => lm.drop_winston_session(&session_id),
        "gauntlet" => lm.drop_gauntlet(&session_id),
        other => return Err(format!("unknown session kind {other:?}")),
    })
}

#[tauri::command]
pub async fn limited_list_conspiracy_hooks() -> Result<Vec<ConspiracyHookDto>, String> {
    Ok(CONSPIRACY_HOOKS
        .iter()
        .map(|h| ConspiracyHookDto {
            card_name: h.card_name.into(),
            flag_name: format!("{:?}", h.flag),
            description: h.description.into(),
        })
        .collect())
}

#[tauri::command]
pub async fn limited_list_chaos_themes() -> Result<Vec<ChaosThemeDto>, String> {
    let themes = ThemedChaosDraft::parse_all(
        "5, DEFAULT, All 15-card Boosters\n\
         10, MODERN, Modern Sets Only\n\
         11, PIONEER, Pioneer Sets Only\n\
         12, STANDARD, Standard Sets Only\n",
    );
    Ok(themes
        .into_iter()
        .map(|t| ChaosThemeDto {
            tag: t.tag,
            label: t.label,
            order_number: t.order_number,
        })
        .collect())
}

#[tauri::command]
pub async fn limited_list_sealed_templates() -> Result<Vec<SealedTemplateMetadataDto>, String> {
    Ok(vec![
        SealedTemplateMetadataDto {
            id: "draft".into(),
            label: "Standard Draft Booster".into(),
            description: "10 commons, 3 uncommons, 1 rare/mythic, 1 land".into(),
            num_packs: 6,
        },
        SealedTemplateMetadataDto {
            id: "cube".into(),
            label: "Cube Pack".into(),
            description: "15 cards drawn at random with no rarity slots".into(),
            num_packs: 6,
        },
    ])
}

fn filter_playable(pool: &[DeckCardIdentity]) -> Vec<PaperCard> {
    pool.iter()
        .filter(|c| card_name_known(&c.name))
        .map(identity_to_paper_card)
        .collect()
}

fn empty_pool_error(supplied: usize) -> String {
    format!(
        "no playable cards in pool — supplied {supplied} cards but the engine can't script any of them yet"
    )
}

#[tauri::command]
pub async fn limited_export_session(
    lm: State<'_, LimitedManager>,
    kind: String,
    session_id: String,
) -> Result<tauri::ipc::Response, String> {
    lm.export_session(&kind, &session_id)
        .map(tauri::ipc::Response::new)
}

#[tauri::command]
pub async fn limited_import_session(
    lm: State<'_, LimitedManager>,
    checkpoint: crate::limited_dto::LimitedEngineCheckpointDto,
) -> Result<crate::limited_dto::LimitedSessionImportDto, String> {
    lm.import_session(checkpoint)
}

#[tauri::command]
pub async fn limited_get_draft_review(
    lm: State<'_, LimitedManager>,
    kind: String,
    session_id: String,
    seat: Option<u32>,
) -> Result<Vec<crate::limited_dto::LimitedDraftDecisionDto>, String> {
    lm.get_draft_review(&kind, &session_id, seat.unwrap_or(0) as usize)
}

#[tauri::command]
pub async fn limited_auto_pick(
    lm: State<'_, LimitedManager>,
    session_id: String,
    seat: Option<u32>,
    card_id: Option<String>,
) -> Result<DraftStateDto, String> {
    lm.auto_pick(&session_id, seat.unwrap_or(0) as usize, card_id.as_deref())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartThemeDto {
    pub set_code: String,
    pub set_name: String,
    pub name: String,
    pub colors: Vec<String>,
    pub variant_count: usize,
    pub preview_card: Option<String>,
    pub preview_set_code: Option<String>,
}

impl From<forge_limited::jumpstart::JumpstartTheme> for JumpstartThemeDto {
    fn from(t: forge_limited::jumpstart::JumpstartTheme) -> Self {
        Self {
            set_code: t.set_code,
            set_name: t.set_name,
            name: t.name,
            colors: t.colors,
            variant_count: t.variant_count,
            preview_card: t.preview_card,
            preview_set_code: t.preview_set_code,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartSetDto {
    pub code: String,
    pub name: String,
    pub themes: Vec<JumpstartThemeDto>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartRollOffersRequestDto {
    pub set_code: String,
    #[serde(default)]
    pub exclude_themes: Vec<String>,
    #[serde(default)]
    pub allowed_themes: Vec<String>,
    #[serde(default = "default_jumpstart_offer_count")]
    pub count: usize,
    pub seed: Option<u64>,
}

fn default_jumpstart_offer_count() -> usize {
    3
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartPackSelectionDto {
    #[serde(default)]
    pub set_code: String,
    pub theme_name: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartOpenPacksRequestDto {
    pub set_code: String,
    pub selections: Vec<JumpstartPackSelectionDto>,
    #[serde(default)]
    pub allowed_themes: Vec<String>,
    #[serde(default)]
    pub opponent_count: usize,
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartOpenedPackDto {
    pub set_code: String,
    pub theme_name: String,
    pub variant_name: String,
    pub colors: Vec<String>,
    pub cards: Vec<DeckCardIdentity>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartBuiltDeckDto {
    pub name: String,
    pub packs: Vec<JumpstartOpenedPackDto>,
    pub cards: Vec<DeckCardIdentity>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpstartOpenResultDto {
    pub player: JumpstartBuiltDeckDto,
    pub opponents: Vec<JumpstartBuiltDeckDto>,
}

fn jumpstart_built_deck_to_dto(
    deck: forge_limited::jumpstart::JumpstartBuiltDeck,
) -> JumpstartBuiltDeckDto {
    let packs = deck
        .packs
        .into_iter()
        .map(|p| JumpstartOpenedPackDto {
            set_code: p.set_code,
            theme_name: p.theme_name,
            variant_name: p.variant_name,
            colors: p.colors,
            cards: p
                .cards
                .iter()
                .map(crate::limited_dto::paper_card_to_identity)
                .collect(),
        })
        .collect();
    let cards = deck
        .cards
        .iter()
        .map(crate::limited_dto::paper_card_to_identity)
        .collect();
    JumpstartBuiltDeckDto {
        name: deck.name,
        packs,
        cards,
    }
}

#[tauri::command]
pub async fn limited_list_jumpstart_sets() -> Result<Vec<JumpstartSetDto>, String> {
    let _ = crate::limited_bootstrap::editions();
    Ok(forge_limited::jumpstart::list_sets()
        .into_iter()
        .map(|s| JumpstartSetDto {
            code: s.code,
            name: s.name,
            themes: s.themes.into_iter().map(JumpstartThemeDto::from).collect(),
        })
        .collect())
}

#[tauri::command]
pub async fn limited_roll_jumpstart_offers(
    request: JumpstartRollOffersRequestDto,
) -> Result<Vec<JumpstartThemeDto>, String> {
    let _ = crate::limited_bootstrap::editions();
    Ok(forge_limited::jumpstart::roll_offers(
        &request.set_code,
        &request.exclude_themes,
        &request.allowed_themes,
        request.count,
        request.seed,
    )?
    .into_iter()
    .map(JumpstartThemeDto::from)
    .collect())
}

#[tauri::command]
pub async fn limited_open_jumpstart_packs(
    request: JumpstartOpenPacksRequestDto,
) -> Result<JumpstartOpenResultDto, String> {
    let _ = crate::limited_bootstrap::editions();
    let pairs: Vec<(String, String)> = request
        .selections
        .into_iter()
        .map(|s| (s.set_code, s.theme_name))
        .collect();
    let result = forge_limited::jumpstart::open_packs(
        &request.set_code,
        &pairs,
        &request.allowed_themes,
        request.opponent_count,
        request.seed,
    )?;
    Ok(JumpstartOpenResultDto {
        player: jumpstart_built_deck_to_dto(result.player),
        opponents: result
            .opponents
            .into_iter()
            .map(jumpstart_built_deck_to_dto)
            .collect(),
    })
}
