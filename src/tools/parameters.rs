// Code is originally from akimbo: https://github.com/jw1912/akimbo under the MIT license
// Modifications from Hobbes: https://github.com/kelseyde/hobbes-chess-engine

#[macro_export]
macro_rules! tunable_params {
    ($($name:ident = $val:expr, $min:literal ..= $max:literal, $spsa:expr;)*) => {
        #[allow(unused)]
        #[cfg(feature = "tuning")]
        use std::sync::atomic::Ordering;

        #[cfg(feature = "tuning")]
        pub fn list_params() {
            $(
                println!(
                    "option name {} type spin default {} min {} max {}",
                    stringify!($name),
                    $name(),
                    $min,
                    $max,
                );
            )*
        }

        #[allow(unused)]
        #[cfg(feature = "tuning")]
        pub fn set_param(name: &str, val: i32) {
            match name {
                $(
                    stringify!($name) => vals::$name.store(val.clamp($min, $max), Ordering::Relaxed),
                )*
                _ => println!("info error unknown option"),
            }
        }

        #[cfg(feature = "tuning")]
        pub fn print_params_ob() {
            $(
                if $spsa {
                    let c_end = (($max - $min) as f32 / 20.0);
                    let r_end = 0.002 / (c_end.min(0.5) / 0.5);
                    println!(
                        "{}, int, {}.0, {}.0, {}.0, {}, {}",
                        stringify!($name),
                        $name(),
                        $min,
                        $max,
                        c_end,
                        r_end,
                    );
                }
            )*
        }

        #[cfg(feature = "tuning")]
        mod vals {
            #[allow(unused)]
            use std::sync::atomic::AtomicI32;
            $(
            #[allow(non_upper_case_globals)]
            pub static $name: AtomicI32 = AtomicI32::new($val);
            )*
        }

        $(
        const _: () = assert!($min <= $val && $val <= $max && $min < $max);

        #[cfg(feature = "tuning")]
        #[inline]
        pub fn $name() -> i32 {
            vals::$name.load(Ordering::Relaxed)
        }

        #[cfg(not(feature = "tuning"))]
        #[inline]
        pub const fn $name() -> i32 {
            $val
        }
        )*
    };
}

#[rustfmt::skip]
tunable_params! {
    // Aspiration Window
    init_delta = 25, 5..=50, true;
    fail_low_delta = 25, 5..=50, true;
    fail_high_delta = 26, 5..=50, true;
    asp_fail_high_reduction = 3, 0..=5, true;

    // Time Management (values are divided by 1000)
    tm_base = 63, 50..=75, true;
    tm_mult = 48, 30..=65, true;
    tm_fm_mult = 35, 20..=50, true;
    tm_hard_scale = 740, 500..=1000, true;
    tm_inc_scale = 771, 500..=1000, true;
    // Cyclic controls are UCI options but excluded from the OpenBench run.
    tm_cyclic_soft_scale = 1000, 500..=2000, false;
    tm_cyclic_hard_scale = 5000, 2000..=8000, false;

    // Node Time Scaling
    node_tm_base = 3055, 2500..=3500, true;
    node_tm_mult = 2380, 2000..=3000, true;
    node_tm_min = 548, 450..=750, true;

    // Score Trend Time Scaling
    score_tm_base = 752, 500..=1000, true;
    score_tm_mult = 52, 0..=100, true;
    score_tm_min = 739, 400..=900, true;
    score_tm_max = 1581, 1000..=2000, true;

    // Move Stability Time Scaling
    move_tm_base = 1223, 1000..=1500, true;
    move_tm_mult = 45, 10..=150, true;
    move_tm_min = 840, 500..=1000, true;

    // TT Cutoffs
    tt_cutoff_quiet_scale = 231, 50..=500, true;
    tt_cutoff_quiet_offset = 53, 5..=150, true;
    tt_cutoff_quiet_max = 1180, 800..=1800, true;
    tt_cutoff_halfmove = 91, 70..=99, true;

    // TT Replacement
    tt_age_penalty = 4, 1..=8, true;
    tt_replace_depth_margin = 4, 0..=8, true;
    tt_replace_pv_bonus = 2, 0..=4, true;

    // Evaluation Difference History
    eval_hist_depth = 7, 2..=12, true;
    eval_hist_scale = 12, 1..=30, true;
    eval_hist_min = -58, -300..=0, true;
    eval_hist_max = 209, 1..=500, true;

    // Hindsight
    hindsight_ext_reduction = 3249, 2100..=4600, true;
    hindsight_ext_eval = 5, -200..=200, true;
    hindsight_red_depth = 2, 2..=6, true;
    hindsight_red_reduction = 2093, 1024..=3048, true;
    hindsight_red_eval = 214, 5..=500, true;

    // Razoring
    razoring_offset = 232, 100..=400, true;
    razoring_scale = 245, 100..=400, true;
    razoring_not_improving = 200, 0..=400, true;
    razoring_max_alpha = 2112, 500..=4000, true;

    // RFP
    rfp_scale_1 = 90, 40..=140, true;
    rfp_scale_2 = 7, 1..=20, true;
    rfp_improving = 75, 40..=150, true;
    rfp_t = 665, 500..=900, true;

    // NMP
    nmp_depth = 3, 2..=6, true;
    nmp_offset = 215, 100..=400, true;
    nmp_scale = 1235, 800..=1500, true;
    nmp_improving = 68, 35..=100, true;
    nmp_r_scale = 140, 40..=300, true;
    nmp_base_r = 7, 3..=9, true;
    nmp_r_div = 623, 400..=900, true;
    nmp_verify_depth = 13, 8..=20, true;
    nmp_verify_scale = 750, 256..=1024, true;

    // ProbCut
    probcut_depth = 3, 2..=6, true;
    probcut_reduction = 3, 1..=6, true;
    probcut_margin = 263, 100..=400, true;
    probcut_improving = 53, 0..=100, true;

    // Internal Iterative Reduction
    iir_depth = 5, 2..=8, true;
    iir_reduction = 1, 0..=2, true;

    // Singular Extensions
    se_depth = 5, 4..=8, true;
    se_tt_depth = 3, 1..=5, true;
    se_depth_offset = 1, 0..=3, true;
    se_depth_div = 2, 2..=4, true;
    se_margin_scale = 1018, 512..=2048, true;
    se_margin_ttpv = 1042, 0..=2048, true;
    se_double_base = 10, 5..=30, true;
    se_double_pv = 145, 50..=300, true;
    se_double_new_pv = 52, 10..=100, true;
    se_triple_base = 97, 50..=200, true;
    se_triple_pv = 362, 250..=450, true;
    se_triple_new_pv = 57, 10..=200, true;
    se_neg_ext = 3, 1..=4, true;

    // LMP
    lmp_base1 = 2951, 2000..=4500, true;
    lmp_base2 = 1296, 500..=2500, true;
    lmp_improving = 262, 150..=450, true;

    // FP
    fp_depth = 14, 8..=20, true;
    fp_scale = 75, 40..=200, true;
    fp_offset = 158, 50..=350, true;
    fp_history = 63, 15..=150, true;

    // HP
    hp_depth = 6, 3..=10, true;
    hp_scale = -1508, -2000..=-500, true;

    // Main Search SEE Pruning
    main_see_quiet_scale = -14, -100..=-1, true;
    main_see_quiet_scale2 = 49, 0..=150, true;
    main_see_quiet_offset = 34, 0..=100, true;
    main_see_quiet_history = 30, 0..=100, true;
    main_see_quiet_max = -1, -100..=0, true;

    main_see_scale = -12, -100..=-1, true;
    main_see_scale2 = 33, 25..=150, true;
    main_see_offset = 13, 5..=50, true;
    main_see_history = 33, 0..=100, true;
    main_see_max = -3, -100..=0, true;

    // LMR
    lmr_depth = 2, 2..=5, true;
    lmr_move_count = 1, 1..=5, true;
    lmr_quiet_base = 6281, 2550..=8550, true;
    lmr_noisy_base = 1467, -3050..=4050, true;

    lmr_quiet_div = 24766, 20000..=28500, true;
    lmr_noisy_div = 30198, 25000..=35000, true;

    lmr_improving = 189, 100..=400, true;
    lmr_ttpv = 1198, 600..=1800, true;
    lmr_ttpv_score = 564, 0..=1200, true;
    lmr_ttpv_depth = 554, 0..=1200, true;
    lmr_tt_score = 480, 250..=600, true;
    lmr_tt_depth = 283, 150..=500, true;
    lmr_history = 451, 300..=800, true;

    // Additional LMR terms
    lmr_corrplexity = 1345, 500..=2500, true;
    lmr_parent_corrplexity = 448, 0..=1200, true;
    lmr_cutnode = 1231, 600..=1800, true;
    lmr_cutnode_no_tt = 1927, 1000..=3000, true;
    lmr_direct_check = 891, 400..=1400, true;
    lmr_offset = 432, 0..=1024, true;
    lmr_fail_highs = 508, 0..=1500, true;
    lmr_fail_high_count = 2, 0..=5, true;
    lmr_deeper_margin = 46, 10..=150, true;
    lmr_shallower_margin = 10, 0..=30, true;

    // History Weights for Pruning and Reductions (divided by 1024)
    search_history_quiet = 1054, 512..=1536, true;
    search_history_cont1 = 1004, 512..=1536, true;
    search_history_cont2 = 1058, 512..=1536, true;
    search_history_noisy = 1028, 512..=1536, true;

    // Cutoff Score Softening
    cutoff_soften_weight = 1, 1..=4, true;

    // Quiet History
    hist_quiet_bonus_mult = 279, 150..=500, true;
    hist_quiet_bonus_max = 916, 800..=1400, true;
    hist_quiet_bonus_base = 123, 25..=250, true;
    hist_quiet_bonus_cutnode = 100, 0..=200, true;
    hist_quiet_malus_mult = 301, 150..=500, true;
    hist_quiet_malus_max = 939, 800..=1400, true;
    hist_quiet_malus_base = 105, 25..=250, true;
    hist_quiet_malus_lower = 60, 0..=150, true;
    hist_quiet_malus_move_count = 6, 0..=15, true;

    // Noisy History
    hist_noisy_bonus_mult = 244, 150..=500, true;
    hist_noisy_bonus_max = 1065, 800..=1400, true;
    hist_noisy_bonus_base = 102, 25..=250, true;
    hist_noisy_bonus_cutnode = 50, 0..=200, true;
    hist_noisy_malus_mult = 290, 150..=500, true;
    hist_noisy_malus_max = 1045, 800..=1400, true;
    hist_noisy_malus_base = 131, 25..=250, true;
    hist_noisy_malus_lower = 60, 0..=150, true;
    hist_noisy_malus_move_count = 6, 0..=15, true;

    // Continuation History
    hist_cont_bonus_mult = 302, 150..=500, true;
    hist_cont_bonus_max = 1069, 800..=1400, true;
    hist_cont_bonus_base = 77, 25..=250, true;
    hist_cont_bonus_cutnode = 50, 0..=200, true;
    hist_cont_malus_mult = 331, 150..=500, true;
    hist_cont_malus_max = 1108, 800..=1400, true;
    hist_cont_malus_base = 106, 25..=250, true;
    hist_cont_malus_lower = 60, 0..=150, true;
    hist_cont_malus_move_count = 6, 0..=15, true;

    // Prior Counter Move
    pcm_scale = 118, 80..=300, true;
    pcm_offset = 76, 45..=120, true;
    pcm_max = 1177, 800..=1600, true;

    // Correction History
    corr_hist_base = 198, 50..=400, true;
    corr_hist_div = 130, 80..=180, true;
    corr_hist_min = -4385, -6000..=-2000, true;
    corr_hist_max = 2335, 1000..=5000, true;
    corr_div = 62, 50..=90, true;

    // Qsearch
    qsearch_lmp = 3, 2..=6, true;
    qsearch_see = -49, -400..=150, true;
    qsearch_hist_bonus = 117, 50..=300, true;
    qsearch_standpat_t = 797, 500..=1024, true;

    // SEE
    see_pawn = 88, 50..=150, true;
    see_knight = 430, 350..=450, true;
    see_bishop = 459, 400..=550, true;
    see_rook = 671, 600..=800, true;
    see_queen = 1231, 1000..=1500, true;

    // Move Picker
    mp_see_base = 62, 40..=100, true;
    mp_see_div = 4, 2..=8, true;

    // Score Noisy
    score_queen_promo = 5142, 2500..=10000, true;
    score_noisy_div = 9, 4..=16, true;

    // Score Quiet
    score_quiet = 1036, 500..=1500, true;
    score_quiet_pawn = 1128, 500..=1500, true;
    score_quiet_cont1 = 1573, 1200..=2000, true;
    score_quiet_cont2 = 1119, 800..=1600, true;
    score_quiet_cont4 = 1063, 600..=1600, true;
    direct_check_bonus = 9644, 9000..=12000, true;

    // Max Histories
    max_quiet_history = 8386, 7500..=15000, true;
    max_noisy_history = 8985, 7500..=15000, true;
    max_cont_history = 7599, 7500..=15000, true;
    max_contcorr_history = 12157, 7500..=15000, true;
    max_corr_history = 11706, 7500..=15000, true;
    max_pawn_history = 7941, 7500..=15000, true;

    // NNUE output
    eval_scale = 400, 250..=550, true;

    // Material Scaling
    mat_scale_pawn = 56, 50..=150, true;
    mat_scale_knight = 416, 350..=450, true;
    mat_scale_bishop = 443, 400..=550, true;
    mat_scale_rook = 647, 600..=800, true;
    mat_scale_queen = 1274, 1000..=1500, true;
    mat_scale_base = 24058, 10000..=40000, true;
    eval_halfmove_scale = 197, 101..=300, true;

    // Piece Values
    value_pawn = 109, 50..=150, true;
    value_knight = 321, 250..=325, true;
    value_bishop = 335, 325..=450, true;
    value_rook = 512, 460..=800, true;
    value_queen = 923, 850..=1500, true;
}
