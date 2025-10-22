pub mod provider;
pub mod conversation;
pub mod safety;
pub mod assessment;
pub mod health_desert;

// Re-export commonly used types with specific names to avoid conflicts
pub use provider::*;
pub use conversation::*;
pub use safety::*;

// Assessment module exports
pub use assessment::{
    AssessmentResult, AssessmentType, PHQ9Assessment, PHQ9Question, 
    GAD7Assessment, GAD7Question, AssessmentSession, CompletedAssessment,
    SeverityLevel as AssessmentSeverityLevel
};

// Health desert module exports  
pub use health_desert::{
    HealthDesert, ShortageType, DesignationType, Coordinates, UserLocation,
    SpecialPopulation, SpecialPopulationResource, CrisisContact, UniversityResource,
    ContactInfo, ProviderRating, RatingCategory, ReferralSession, ReferralStatus,
    ReferralStep, ReferralStepType, StepStatus, SymptomSeverity,
    SeverityLevel as HealthDesertSeverityLevel
};
