use std::sync::Arc;
use tokio::sync::RwLock;
use crate::services::{ProviderMatcher, ChicagoDataService, ChatHandler, AssessmentService, HealthDesertService, ReferralService};

#[derive(Clone)]
pub struct AppState {
    pub chat_handler: Arc<ChatHandler>,
    pub provider_matcher: Arc<ProviderMatcher>,
    pub chicago_data: Arc<ChicagoDataService>,
    pub assessment_service: Arc<RwLock<AssessmentService>>,
    pub health_desert_service: Arc<RwLock<HealthDesertService>>,
    pub referral_service: Arc<RwLock<ReferralService>>,
}
