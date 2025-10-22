use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentSession {
    pub id: String,
    pub conversation_id: String,
    pub user_id: Option<String>,
    pub assessments: Vec<CompletedAssessment>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub status: AssessmentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AssessmentStatus {
    InProgress,
    Completed,
    Abandoned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedAssessment {
    pub assessment_type: AssessmentType,
    pub responses: HashMap<String, AssessmentResponse>,
    pub score: Option<AssessmentScore>,
    pub completed_at: DateTime<Utc>,
    pub interpretation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AssessmentType {
    PHQ9,      // Patient Health Questionnaire-9 (Depression)
    GAD7,      // Generalized Anxiety Disorder-7
    DSM5Level1, // DSM-5 Level 1 Cross-Cutting Symptom Measure
    PCL5,      // PTSD Checklist for DSM-5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AssessmentResponse {
    Likert(u8),     // 0-4 scale typically
    Boolean(bool),   // Yes/No questions
    MultipleChoice(String), // Selected option
    Text(String),    // Free text response
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentScore {
    pub raw_score: u32,
    pub max_possible: u32,
    pub severity_level: SeverityLevel,
    pub percentile: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SeverityLevel {
    Minimal,
    Mild,
    Moderate,
    ModeratelySevere,
    Severe,
    VeryHigh,
}

// PHQ-9 Depression Screening
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PHQ9Assessment {
    pub questions: Vec<PHQ9Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PHQ9Question {
    pub id: String,
    pub text: String,
    pub scale: Vec<PHQ9ScaleOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PHQ9ScaleOption {
    pub value: u8,
    pub label: String,
    pub description: String,
}

// GAD-7 Anxiety Screening
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GAD7Assessment {
    pub questions: Vec<GAD7Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GAD7Question {
    pub id: String,
    pub text: String,
    pub scale: Vec<GAD7ScaleOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GAD7ScaleOption {
    pub value: u8,
    pub label: String,
    pub description: String,
}

// DSM-5 Level 1 Cross-Cutting Symptom Measure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DSM5Level1Assessment {
    pub domains: Vec<DSM5Domain>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DSM5Domain {
    pub id: String,
    pub name: String,
    pub description: String,
    pub questions: Vec<DSM5Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DSM5Question {
    pub id: String,
    pub text: String,
    pub scale: Vec<DSM5ScaleOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DSM5ScaleOption {
    pub value: u8,
    pub label: String,
    pub description: String,
}

impl Default for PHQ9Assessment {
    fn default() -> Self {
        Self {
            questions: vec![
                PHQ9Question {
                    id: "phq9_1".to_string(),
                    text: "Little interest or pleasure in doing things".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_2".to_string(),
                    text: "Feeling down, depressed, or hopeless".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_3".to_string(),
                    text: "Trouble falling or staying asleep, or sleeping too much".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_4".to_string(),
                    text: "Feeling tired or having little energy".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_5".to_string(),
                    text: "Poor appetite or overeating".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_6".to_string(),
                    text: "Feeling bad about yourself — or that you are a failure or have let yourself or your family down".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_7".to_string(),
                    text: "Trouble concentrating on things, such as reading the newspaper or watching television".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_8".to_string(),
                    text: "Moving or speaking so slowly that other people could have noticed. Or the opposite — being so fidgety or restless that you have been moving around a lot more than usual".to_string(),
                    scale: phq9_scale(),
                },
                PHQ9Question {
                    id: "phq9_9".to_string(),
                    text: "Thoughts that you would be better off dead, or of hurting yourself".to_string(),
                    scale: phq9_scale(),
                },
            ],
        }
    }
}

impl Default for GAD7Assessment {
    fn default() -> Self {
        Self {
            questions: vec![
                GAD7Question {
                    id: "gad7_1".to_string(),
                    text: "Feeling nervous, anxious, or on edge".to_string(),
                    scale: gad7_scale(),
                },
                GAD7Question {
                    id: "gad7_2".to_string(),
                    text: "Not being able to stop or control worrying".to_string(),
                    scale: gad7_scale(),
                },
                GAD7Question {
                    id: "gad7_3".to_string(),
                    text: "Worrying too much about different things".to_string(),
                    scale: gad7_scale(),
                },
                GAD7Question {
                    id: "gad7_4".to_string(),
                    text: "Trouble relaxing".to_string(),
                    scale: gad7_scale(),
                },
                GAD7Question {
                    id: "gad7_5".to_string(),
                    text: "Being so restless that it is hard to sit still".to_string(),
                    scale: gad7_scale(),
                },
                GAD7Question {
                    id: "gad7_6".to_string(),
                    text: "Becoming easily annoyed or irritable".to_string(),
                    scale: gad7_scale(),
                },
                GAD7Question {
                    id: "gad7_7".to_string(),
                    text: "Feeling afraid, as if something awful might happen".to_string(),
                    scale: gad7_scale(),
                },
            ],
        }
    }
}

impl Default for DSM5Level1Assessment {
    fn default() -> Self {
        Self {
            domains: vec![
                DSM5Domain {
                    id: "depression".to_string(),
                    name: "Depression".to_string(),
                    description: "Feelings of sadness, emptiness, or irritability".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_dep_1".to_string(),
                            text: "Little interest or pleasure in doing things?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_dep_2".to_string(),
                            text: "Feeling down, depressed, or hopeless?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "anxiety".to_string(),
                    name: "Anxiety".to_string(),
                    description: "Feelings of nervousness, anxiety, or fear".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_anx_1".to_string(),
                            text: "Feeling nervous, anxious, fearful, or on edge?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_anx_2".to_string(),
                            text: "Feeling panic or being frightened?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "anger".to_string(),
                    name: "Anger".to_string(),
                    description: "Feelings of irritability or anger".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_ang_1".to_string(),
                            text: "Feeling more irritated, grouchy, or angry than usual?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "mania".to_string(),
                    name: "Mania".to_string(),
                    description: "Elevated, expansive, or irritable mood".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_man_1".to_string(),
                            text: "Feeling unusually happy, outgoing, energetic, or high?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_man_2".to_string(),
                            text: "Sleeping less than usual, but still having lots of energy?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "psychosis".to_string(),
                    name: "Psychosis".to_string(),
                    description: "Unusual thoughts, experiences, or perceptions".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_psy_1".to_string(),
                            text: "Seeing things other people couldn't see or hearing voices?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_psy_2".to_string(),
                            text: "Believing things other people didn't believe were true?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "sleep".to_string(),
                    name: "Sleep Problems".to_string(),
                    description: "Difficulties with sleep patterns".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_sle_1".to_string(),
                            text: "Trouble falling asleep or staying asleep?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_sle_2".to_string(),
                            text: "Sleeping more than usual?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "memory".to_string(),
                    name: "Memory".to_string(),
                    description: "Problems with memory or thinking clearly".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_mem_1".to_string(),
                            text: "Having trouble with memory (e.g., learning new information) or with location (e.g., finding your way home)?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "repetitive".to_string(),
                    name: "Repetitive Thoughts and Behaviors".to_string(),
                    description: "Unwanted repetitive thoughts or behaviors".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_rep_1".to_string(),
                            text: "Being bothered by repeated thoughts, urges, or images that were unwanted and made you feel anxious or uncomfortable?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_rep_2".to_string(),
                            text: "Feeling driven to perform certain behaviors or mental acts over and over again?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "dissociation".to_string(),
                    name: "Dissociation".to_string(),
                    description: "Feeling disconnected from yourself or your surroundings".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_dis_1".to_string(),
                            text: "Feeling detached or disconnected from yourself, your body, your physical surroundings, or your memories?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "personality".to_string(),
                    name: "Personality Functioning".to_string(),
                    description: "Problems with relationships and self-image".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_per_1".to_string(),
                            text: "Not knowing who you really are or what you want out of life?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_per_2".to_string(),
                            text: "Not feeling close to other people or enjoying your relationships with them?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
                DSM5Domain {
                    id: "substance".to_string(),
                    name: "Substance Use".to_string(),
                    description: "Problems with alcohol or drug use".to_string(),
                    questions: vec![
                        DSM5Question {
                            id: "dsm5_sub_1".to_string(),
                            text: "Drinking at least 4 drinks of any kind of alcohol in a single day?".to_string(),
                            scale: dsm5_scale(),
                        },
                        DSM5Question {
                            id: "dsm5_sub_2".to_string(),
                            text: "Using any of the following medicines ON YOUR OWN (without a doctor's prescription, in greater amounts or longer than prescribed): painkillers, stimulants, sedatives or tranquilizers, or drugs of abuse?".to_string(),
                            scale: dsm5_scale(),
                        },
                    ],
                },
            ],
        }
    }
}

fn phq9_scale() -> Vec<PHQ9ScaleOption> {
    vec![
        PHQ9ScaleOption {
            value: 0,
            label: "Not at all".to_string(),
            description: "Not at all".to_string(),
        },
        PHQ9ScaleOption {
            value: 1,
            label: "Several days".to_string(),
            description: "Several days".to_string(),
        },
        PHQ9ScaleOption {
            value: 2,
            label: "More than half the days".to_string(),
            description: "More than half the days".to_string(),
        },
        PHQ9ScaleOption {
            value: 3,
            label: "Nearly every day".to_string(),
            description: "Nearly every day".to_string(),
        },
    ]
}

fn gad7_scale() -> Vec<GAD7ScaleOption> {
    vec![
        GAD7ScaleOption {
            value: 0,
            label: "Not at all".to_string(),
            description: "Not at all".to_string(),
        },
        GAD7ScaleOption {
            value: 1,
            label: "Several days".to_string(),
            description: "Several days".to_string(),
        },
        GAD7ScaleOption {
            value: 2,
            label: "More than half the days".to_string(),
            description: "More than half the days".to_string(),
        },
        GAD7ScaleOption {
            value: 3,
            label: "Nearly every day".to_string(),
            description: "Nearly every day".to_string(),
        },
    ]
}

fn dsm5_scale() -> Vec<DSM5ScaleOption> {
    vec![
        DSM5ScaleOption {
            value: 0,
            label: "None".to_string(),
            description: "None or not at all".to_string(),
        },
        DSM5ScaleOption {
            value: 1,
            label: "Slight".to_string(),
            description: "Slight or rare, less than a day or two".to_string(),
        },
        DSM5ScaleOption {
            value: 2,
            label: "Mild".to_string(),
            description: "Mild or several days".to_string(),
        },
        DSM5ScaleOption {
            value: 3,
            label: "Moderate".to_string(),
            description: "Moderate or more than half the days".to_string(),
        },
        DSM5ScaleOption {
            value: 4,
            label: "Severe".to_string(),
            description: "Severe or nearly every day".to_string(),
        },
    ]
}

// Assessment request/response structures for API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentRequest {
    pub conversation_id: String,
    pub assessment_type: AssessmentType,
    pub responses: HashMap<String, AssessmentResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentResult {
    pub assessment_type: AssessmentType,
    pub score: AssessmentScore,
    pub interpretation: String,
    pub recommendations: Vec<String>,
    pub suggested_specialties: Vec<String>,
    pub urgency_level: UrgencyLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UrgencyLevel {
    Routine,      // Schedule within 2-4 weeks
    Priority,     // Schedule within 1-2 weeks
    Urgent,       // Schedule within 2-3 days
    Emergency,    // Immediate attention needed
}

