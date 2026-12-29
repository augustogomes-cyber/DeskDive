//! Deterministic guard against "done" claims with no recorded desktop action.
//! Inspired by Notchling's claim-vs-record check, but local and rule-based.

use crate::telemetry::history::{HistoryDisposition, HistoryStep};

pub(super) fn executed_action_count(steps: &[HistoryStep]) -> usize {
    steps
        .iter()
        .filter(|s| {
            !s.dry_run
                && matches!(
                    s.disposition,
                    HistoryDisposition::Executed
                        | HistoryDisposition::Verified
                        | HistoryDisposition::AppliedUnverified
                )
        })
        .count()
}

pub(super) fn unsupported_completion_claim(answer: &str, executed_actions: usize) -> bool {
    if executed_actions > 0 {
        return false;
    }
    let t = answer.trim().to_lowercase();
    if t.is_empty() {
        return false;
    }
    if has_uncertainty(&t) {
        return false;
    }
    has_action_completion_claim(&t)
}

fn has_uncertainty(t: &str) -> bool {
    [
        "can't confirm",
        "cannot confirm",
        "not confirmed",
        "unconfirmed",
        "couldn't",
        "could not",
        "didn't",
        "did not",
        "wasn't",
        "was not",
        "unable",
        "failed",
        "n?o consegui",
        "nao consegui",
        "n?o foi poss?vel",
        "nao foi possivel",
        "n?o pude",
        "nao pude",
        "n?o confirmado",
        "nao confirmado",
        "sem confirma??o",
        "sem confirmacao",
        "n?o executei",
        "nao executei",
        "nenhuma a??o",
        "nenhuma acao",
        "n?o fiz",
        "nao fiz",
        "i can",
        "i can't",
        "if you want",
        "would you like",
        "shall i",
        "quer que eu",
        "posso",
        "preciso",
    ]
    .iter()
    .any(|p| t.contains(p))
}

fn has_action_completion_claim(t: &str) -> bool {
    // Strong, specific claims that an action on the computer already happened.
    const PATTERNS: &[&str] = &[
        "i clicked",
        "i pressed",
        "i typed",
        "i sent",
        "i submitted",
        "i opened",
        "i closed",
        "i deleted",
        "i removed",
        "i saved",
        "i moved",
        "i dragged",
        "i scrolled",
        "i pasted",
        "i copied",
        "i selected",
        "i launched",
        "i installed",
        "i renamed",
        "i filled",
        "i logged in",
        "i signed in",
        "clicked the",
        "pressed the",
        "typed the",
        "sent the",
        "opened the",
        "closed the",
        "deleted the",
        "saved the",
        "message sent",
        "email sent",
        "file saved",
        "file deleted",
        "app opened",
        "already sent",
        "already deleted",
        "already saved",
        "has been sent",
        "has been deleted",
        "has been saved",
        "has been opened",
        "have sent",
        "have deleted",
        "have opened",
        "cliquei",
        "apertei",
        "digitei",
        "enviei",
        "abri",
        "fechei",
        "deletei",
        "exclu?",
        "exclui",
        "salvei",
        "movi",
        "arrastei",
        "rolei",
        "colei",
        "copiei",
        "selecionei",
        "executei",
        "instalei",
        "renomeei",
        "preenchi",
        "mensagem enviada",
        "email enviado",
        "arquivo salvo",
        "arquivo exclu?do",
        "arquivo excluido",
        "j? enviei",
        "ja enviei",
        "j? abri",
        "ja abri",
        "j? cliquei",
        "ja cliquei",
        "foi enviado",
        "foi salva",
        "foi salvo",
        "foi aberto",
        "foi aberta",
    ];
    PATTERNS.iter().any(|p| t.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::history::{
        HistoryAction, HistoryDescriptor, HistoryDisposition, HistoryStep, HistoryVersion,
    };

    fn step(disposition: HistoryDisposition, dry_run: bool) -> HistoryStep {
        HistoryStep {
            version: HistoryVersion::V1,
            action: HistoryAction::Click,
            descriptor: HistoryDescriptor::NonSpatial,
            display_ref: 0,
            offset_ms: 0,
            disposition,
            confirmed: false,
            dry_run,
        }
    }

    #[test]
    fn flags_sent_claim_without_actions() {
        assert!(unsupported_completion_claim("Email sent!", 0));
        assert!(unsupported_completion_claim(
            "I clicked the Send button.",
            0
        ));
        assert!(unsupported_completion_claim("J? enviei a mensagem.", 0));
    }

    #[test]
    fn allows_claim_when_actions_were_executed() {
        assert!(!unsupported_completion_claim("Email sent!", 1));
    }

    #[test]
    fn ignores_uncertain_or_non_action_answers() {
        assert!(!unsupported_completion_claim("I couldn't confirm that.", 0));
        assert!(!unsupported_completion_claim(
            "I can open it if you want.",
            0
        ));
        assert!(!unsupported_completion_claim("The button says Send.", 0));
        assert!(!unsupported_completion_claim("Done.", 0));
    }

    #[test]
    fn counts_only_real_non_dry_run_actions() {
        let steps = vec![
            step(HistoryDisposition::Planned, false),
            step(HistoryDisposition::Executed, true),
            step(HistoryDisposition::Blocked, false),
        ];
        assert_eq!(executed_action_count(&steps), 0);
        let steps = vec![step(HistoryDisposition::AppliedUnverified, false)];
        assert_eq!(executed_action_count(&steps), 1);
    }
}
