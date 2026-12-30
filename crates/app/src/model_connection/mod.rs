mod api_key;
mod api_key_view;
mod connection_problem_view;
mod connection_test;
mod connection_view;
mod model_choice_view;
mod model_list;
mod model_setup;
mod model_setup_view;
mod provider_choice_view;
mod provider_groups;
mod provider_profiles;
mod thinking_effort_view;

pub(crate) use api_key::ActiveApiKey;
pub(crate) use connection_test::ConnectionTestState;
pub(crate) use model_list::ModelListState;
pub(crate) use model_setup::ModelSetupStep;
pub(crate) use provider_profiles::{ChosenModel, RemovedProviderProfile};

use lyrics_core::api_provider::{ApiProviderPreset, AudioModelDescriptor};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct ModelConnectionState {
    pub(crate) active_api_key: Option<ActiveApiKey>,
    pub(crate) session_api_keys: HashMap<Uuid, String>,
    pub(crate) models: Vec<AudioModelDescriptor>,
    pub(crate) model_list: ModelListState,
    pub(crate) model_list_request_number: u64,
    pub(crate) connection_test: ConnectionTestState,
    pub(crate) connection_test_request_number: u64,
    pub(crate) advanced_details_open: bool,
    pub(crate) setup_step: Option<ModelSetupStep>,
    pub(crate) models_chosen_before: HashMap<(Uuid, ApiProviderPreset), ChosenModel>,
    pub(crate) removed_profiles: HashMap<u64, RemovedProviderProfile>,
}
