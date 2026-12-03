use crate::practice::exercise_types::EXERCISES;
use std::collections::HashMap;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::planned_handoff::PlannedRoundTicket;

pub(crate) fn next_variant_for_ticket(
    query: &HashMap<String, String>,
    ticket: &PlannedRoundTicket,
) -> Option<ExerciseVariant> {
    let selected = query.get("types")?;
    EXERCISES.into_iter().find(|variant| {
        selected
            .split(',')
            .any(|value| value.trim() == variant.seed_token())
            && (if ticket.definition_id == "multiple-choice" {
                variant.is_mcq()
            } else if ticket.definition_id == "matching" {
                !variant.is_mcq()
            } else {
                false
            })
    })
}

const GENERATION: &str = "plan_generation";
const INSTANCE: &str = "plan_instance";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TicketQueryError {
    MissingField,
    InvalidGeneration,
    EmptyInstance,
}

pub(crate) fn write_ticket(query: &mut HashMap<String, String>, ticket: &PlannedRoundTicket) {
    query.insert(GENERATION.to_owned(), ticket.generation.to_string());
    query.insert(INSTANCE.to_owned(), ticket.instance_id.clone());
}

pub(crate) fn read_ticket(
    query: &HashMap<String, String>,
    definition_id: &'static str,
) -> Result<Option<PlannedRoundTicket>, TicketQueryError> {
    match (query.get(GENERATION), query.get(INSTANCE)) {
        (None, None) => Ok(None),
        (Some(generation), Some(instance_id)) => {
            let generation = generation
                .parse::<u64>()
                .map_err(|_| TicketQueryError::InvalidGeneration)?;
            if instance_id.is_empty()
                || instance_id.len() > 256
                || instance_id.trim() != instance_id
                || instance_id.chars().any(char::is_control)
            {
                return Err(TicketQueryError::EmptyInstance);
            }
            Ok(Some(PlannedRoundTicket {
                generation,
                instance_id: instance_id.clone(),
                definition_id,
            }))
        }
        _ => Err(TicketQueryError::MissingField),
    }
}

