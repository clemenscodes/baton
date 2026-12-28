use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use process_application::completion::Completion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CompletionRecord {
    Output { output: Vec<u8> },
    ExitCode { exit_code: i32 },
    Absence,
}

impl Layer for CompletionRecord {
    type Layer = InfrastructureLayer;
}

impl From<CompletionRecord> for Option<Completion> {
    fn from(completion_record: CompletionRecord) -> Self {
        match completion_record {
            CompletionRecord::Output { output } => Some(Completion::Success { output }),
            CompletionRecord::ExitCode { exit_code } => {
                let status = format!("exit status: {exit_code}");
                let maybe_code = Some(exit_code);
                Some(Completion::Failure { status, maybe_code })
            }
            CompletionRecord::Absence => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_the_completion_of_a_program_or_its_absence() {
        let output = b"lock".to_vec();
        let completion_records = [
            CompletionRecord::Output {
                output: output.clone(),
            },
            CompletionRecord::ExitCode { exit_code: 3 },
            CompletionRecord::Absence,
        ];

        let completions = completion_records.map(Option::<Completion>::from);

        let failure = Completion::Failure {
            status: String::from("exit status: 3"),
            maybe_code: Some(3),
        };
        assert_eq!(
            completions,
            [Some(Completion::Success { output }), Some(failure), None]
        );
    }
}
