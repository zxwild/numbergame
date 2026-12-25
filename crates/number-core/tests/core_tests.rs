use number_core::*;
use rand::SeedableRng;
use rand::rngs::StdRng;

const DEFAULT_CONFIG_TOML: &str = include_str!("../../../config/default_config.toml");
const RU_FTL: &str = include_str!("../../../locales/ru.ftl");
const EN_FTL: &str = include_str!("../../../locales/en.ftl");

#[test]
fn default_config_parses_and_validates() {
    let cfg = GameConfig::from_toml_str(DEFAULT_CONFIG_TOML).expect("default config must parse");
    assert_eq!(cfg.default_language, "en");
    assert_eq!(cfg.adaptive.stages.len(), 6);
    for stage in &cfg.adaptive.stages {
        let pairs = valid_pairs_for_stage(stage);
        assert!(
            !pairs.is_empty(),
            "stage {} should have valid pairs",
            stage.id
        );
        for &(l, r) in &pairs {
            assert!(l + r <= 10, "sum must never exceed 10");
            assert!(l + r >= stage.min_sum && l + r <= stage.max_sum);
            if !stage.allow_zero {
                assert!(l > 0 && r > 0);
            }
            if !stage.allow_both_zero {
                assert!(!(l == 0 && r == 0));
            }
        }
    }
}

#[test]
fn final_stage_includes_zero_plus_zero_and_ten() {
    let cfg = GameConfig::from_toml_str(DEFAULT_CONFIG_TOML).unwrap();
    let final_stage = cfg.adaptive.stages.last().unwrap();
    let pairs = valid_pairs_for_stage(final_stage);
    assert!(pairs.contains(&(0, 0)));
    assert!(pairs.contains(&(0, 10)));
    assert!(pairs.contains(&(10, 0)));
    assert!(pairs.contains(&(5, 5)));
    // Total pairs for 0 <= l + r <= 10 is sum_{s=0}^{10} (s + 1) = 66
    assert_eq!(pairs.len(), 66);
}

#[test]
fn generator_avoids_immediate_repeats_and_builds_three_groups() {
    let cfg = GameConfig::from_toml_str(DEFAULT_CONFIG_TOML).unwrap();
    let stage = &cfg.adaptive.stages[1];
    let mut rng = StdRng::seed_from_u64(42);

    let mut prev: Option<ArithmeticProblem> = None;
    for _ in 0..40 {
        let prob = generate_problem(stage, prev.as_ref(), &mut rng);
        assert_eq!(prob.left + prob.right, prob.answer);
        assert!(prob.answer <= 10);
        assert_eq!(prob.groups[0].role, GroupRole::Source);
        assert_eq!(prob.groups[1].role, GroupRole::Source);
        assert_eq!(prob.groups[2].role, GroupRole::Target);
        assert_eq!(prob.groups[0].initial_count, prob.left);
        assert_eq!(prob.groups[1].initial_count, prob.right);
        assert_eq!(prob.groups[2].initial_count, 0);
        assert_eq!(prob.total_initial_items(), prob.answer);
        if let Some(ref p) = prev {
            assert!(!(p.left == prob.left && p.right == prob.right));
        }
        prev = Some(prob);
    }
}

#[test]
fn equation_formatting_and_subtraction_model() {
    let add = ArithmeticProblem::addition(3, 4);
    assert_eq!(add.format_equation(None), "3 + 4 = ?");
    assert_eq!(add.format_equation(Some(7)), "3 + 4 = 7");
    assert!(add.is_correct(7));
    assert!(!add.is_correct(6));

    let sub = ArithmeticProblem::subtraction(7, 3);
    assert_eq!(sub.answer, 4);
    assert_eq!(sub.format_equation(None), "7 − 3 = ?");
    assert_eq!(sub.groups[0].role, GroupRole::Source);
    assert_eq!(sub.groups[0].initial_count, 7);
    assert_eq!(sub.groups[1].role, GroupRole::Discard);
}

#[test]
fn adaptive_difficulty_promotes_and_demotes() {
    let cfg = AdaptiveConfig::default();
    let mut progress = DifficultyProgress::default();
    assert_eq!(progress.current_stage, 0);

    // 3 consecutive correct answers -> promote to stage 1
    assert_eq!(
        progress.record_outcome(true, &cfg),
        DifficultyTransition::Stayed(0)
    );
    assert_eq!(
        progress.record_outcome(true, &cfg),
        DifficultyTransition::Stayed(0)
    );
    assert_eq!(
        progress.record_outcome(true, &cfg),
        DifficultyTransition::Promoted { from: 0, to: 1 }
    );
    assert_eq!(progress.current_stage, 1);

    // 2 consecutive wrong answers -> demote back to stage 0
    assert_eq!(
        progress.record_outcome(false, &cfg),
        DifficultyTransition::Stayed(1)
    );
    assert_eq!(
        progress.record_outcome(false, &cfg),
        DifficultyTransition::Demoted { from: 1, to: 0 }
    );
    assert_eq!(progress.current_stage, 0);
}

#[test]
fn profile_manager_instant_start_and_persistence() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profiles.json");
    let adaptive = AdaptiveConfig::default();

    let created_id = {
        let storage = JsonFileProfileStorage::new(&path);
        let mut mgr =
            ProfileManager::load_or_init_with_default(storage, "en", "Player").unwrap();
        assert_eq!(mgr.profiles().len(), 1);
        assert_eq!(mgr.active_profile().unwrap().name, "Player");

        let id = mgr.create_profile("Mia", "owl").unwrap();
        mgr.record_attempt(true, &adaptive).unwrap();
        mgr.record_attempt(true, &adaptive).unwrap();
        let tr = mgr.record_attempt(true, &adaptive).unwrap();
        assert_eq!(tr, DifficultyTransition::Promoted { from: 0, to: 1 });
        id
    };

    // Reload from disk and verify persistence
    let storage = JsonFileProfileStorage::new(&path);
    let mgr = ProfileManager::load_or_init_with_default(storage, "en", "Player").unwrap();
    assert_eq!(mgr.profiles().len(), 2);
    assert_eq!(mgr.active_profile_id(), Some(created_id));
    let active = mgr.active_profile().unwrap();
    assert_eq!(active.name, "Mia");
    assert_eq!(active.avatar_id, "owl");
    assert_eq!(active.difficulty.current_stage, 1);
    assert_eq!(active.stats.total_correct, 3);
    assert_eq!(active.stats.highest_stage_reached, 1);
}

#[test]
fn localization_loads_en_default_and_ru_with_arguments() {
    let mut i18n =
        LocalizationManager::from_entries(&[("en", EN_FTL), ("ru", RU_FTL)], "en").unwrap();
    assert_eq!(i18n.active_locale(), "en");
    assert_eq!(i18n.t("scene-kitchen_table"), "Kitchen Table");
    assert_eq!(i18n.t_int("hud-level", "level", 2), "Lv. 2");

    i18n.set_locale_or_default("ru-RU");
    assert_eq!(i18n.active_locale(), "ru");
    assert_eq!(i18n.t("scene-kitchen_table"), "Стол на кухне");
    assert_eq!(i18n.t_int("hud-level", "level", 2), "Ур. 2");
}
