use super::ModelSetupStep;
use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use gpui::Context;
use lyrics_runtime::model_testing::{test_audio_model_connection, ConnectionTestResult};
use std::time::Duration;

const PASSED_TEST_VISIBLE_DURATION: Duration = Duration::from_millis(1_400);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum ConnectionTestState {
    #[default]
    NotTested,
    Testing,
    Passed(Duration),
    Failed(String),
}

impl LyricsTranscriberApp {
    pub(super) fn start_connection_test(&mut self, cx: &mut Context<Self>) {
        if !self.commit_typed_api_key(cx) || !self.connection_can_be_tested(cx) {
            return;
        }
        let Some(profile) = self.active_profile() else {
            return;
        };
        self.model_connection.connection_test = ConnectionTestState::Testing;
        self.model_connection.connection_test_request_number += 1;
        let request_number = self.model_connection.connection_test_request_number;
        let api_key = self.resolved_api_key(&profile);
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            let result = test_audio_model_connection(&profile, api_key.as_ref())
                .map_err(|error| format!("{error:#}"));
            let _ = sender.send_blocking(BackgroundEvent::ConnectionTestFinished {
                request_number,
                result,
            });
        });
        cx.notify();
    }

    pub(crate) fn finish_connection_test(
        &mut self,
        request_number: u64,
        result: Result<ConnectionTestResult, String>,
        cx: &mut Context<Self>,
    ) {
        if request_number != self.model_connection.connection_test_request_number {
            return;
        }
        self.model_connection.connection_test = match result {
            Ok(test) => {
                self.close_model_setup_after_passed_test(request_number, cx);
                ConnectionTestState::Passed(test.latency)
            }
            Err(error) => {
                self.log_runtime_error(format!("connection test failed: {error}"), cx);
                ConnectionTestState::Failed(error)
            }
        };
    }

    fn close_model_setup_after_passed_test(&self, request_number: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(PASSED_TEST_VISIBLE_DURATION)
                .await;
            let _ = this.update(cx, |app, cx| {
                let still_shown = app.model_connection.setup_step == Some(ModelSetupStep::Test)
                    && app.model_connection.connection_test_request_number == request_number;
                if still_shown {
                    app.close_model_setup(cx);
                }
            });
        })
        .detach();
    }
}
