mod adapter;
mod compile;
mod core;
mod memory;
pub mod plan;
mod source;
mod verify;

pub use adapter::{
    EvidenceBundle, EvidenceFragment, EvidenceKind, WeavatrixAdapter, WeavatrixConfig,
    WeavatrixError,
};
pub use compile::{certificate, certified, context};
pub use core::{budget, definition, fold, hints, languages, layers, mechanisms, snapshot};
pub use memory::{refactor_native, refactor_preview, run_memory};
pub use plan::intent as plan_intent;
pub(crate) use source as source_followup;

pub use budget::{BudgetPin, adaptive_budget};
pub use certified::compile_certified_bundle;
pub use context::{
    CompiledEvidenceBundle, compile_evidence_bundle, compile_evidence_bundle_layered,
    compile_probe_bundle,
};
pub use fold::{
    DEFAULT_SOURCE_GLOB, fold_text, graph_seed, is_graph_symbol, is_source_file_name,
    named_crate_scope, named_source_files, search_glob, segment_identifier, window_covers_span,
};
pub use hints::{IntentHint, PlanHints};
pub use languages::{LanguageInventory, inventory};
pub use plan::asks_for_coverage;
pub use plan_intent::{
    TaskIntent, asks_for_dead_production, asks_for_duplicate_share, asks_for_prior_attempts, detect,
};
pub use refactor_native::{NATIVE_PLAN_OPERATIONS, NATIVE_PLANNER_BUILT};
pub use refactor_preview::{PreviewChange, RefactorPreview, preview_refactor_plan};
pub use run_memory::{PriorRunEvent, PriorRunMemory};
pub use snapshot::repository_snapshot;
pub use verify::{EvidenceSufficiency, assess_compiled};

#[cfg(test)]
mod contract_tests {
    #[test]
    fn first_party_plan_contract_is_available() {
        let limits = weavatrix_refactor_plan::RefactorPlanLimits::default();
        assert!(limits.max_operations > 0);
        // 2.17.17 is the floor; a dependent may patch in a later 2.17 engine.
        let patch = weavatrix_rust::VERSION
            .strip_prefix("2.17.")
            .and_then(|patch| patch.parse::<u32>().ok());
        assert!(
            patch.is_some_and(|patch| patch >= 17),
            "weavatrix-rust {} is outside 2.17.17..2.18",
            weavatrix_rust::VERSION
        );
    }

    #[cfg(feature = "native-refactor")]
    #[test]
    fn native_plan_operations_are_declared_and_exclude_apply() {
        use weavatrix_rust_refactor::operations::Operation;
        assert_eq!(weavatrix_rust_refactor::VERSION, "0.1.13");
        assert_eq!(weavatrix_rust_refactor::CONTRACT_VERSION, 4);
        for name in crate::NATIVE_PLAN_OPERATIONS {
            assert!(
                Operation::from_name(name).is_some(),
                "{name} is not declared"
            );
        }
        for writer in ["apply_edit_plan", "rollback_last_apply"] {
            assert!(!crate::NATIVE_PLAN_OPERATIONS.contains(&writer));
        }
    }
}
