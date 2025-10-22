use crate::models::*;
use crate::services::{SafetyEngine, ProviderMatcher};
use crate::utils::distance::format_distance;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use log::{info, error, debug};
use anyhow::Result;

pub struct ChatHandler {
    safety_engine: Arc<SafetyEngine>,
    provider_matcher: Arc<ProviderMatcher>,
    conversations: Arc<RwLock<HashMap<String, Conversation>>>,
}

impl ChatHandler {
    pub fn new(safety_engine: SafetyEngine, provider_matcher: ProviderMatcher) -> Self {
        Self {
            safety_engine: Arc::new(safety_engine),
            provider_matcher: Arc::new(provider_matcher),
            conversations: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn handle_message(&self, request: ChatRequest) -> Result<ChatResponse> {
        info!("💬 Processing chat message: {:.50}...", request.message);

        // Get or create conversation
        let mut conversation = self.get_or_create_conversation(request.conversation_id).await;

        // Add user message to conversation
        let _message_id = conversation.add_message(MessageRole::User, request.message.clone());

        // Perform safety assessment FIRST
        let safety_assessment = self.safety_engine.assess_safety(&request.message, &conversation).await;

        // Check if intervention is needed
        if let Some(intervention) = self.safety_engine.create_intervention_response(&safety_assessment) {
            info!("🚨 Safety intervention triggered for conversation {}", conversation.id);

            // Update conversation with safety assessment
            conversation.safety_assessments.push(safety_assessment.clone());

            // Update escalation level based on risk
            let escalation_level = match safety_assessment.risk_level {
                RiskLevel::Critical => EscalationLevel::Critical,
                RiskLevel::High => EscalationLevel::High,
                RiskLevel::Moderate => EscalationLevel::Moderate,
                RiskLevel::Low => EscalationLevel::Low,
                RiskLevel::None => EscalationLevel::None,
            };

            conversation.update_escalation_level(escalation_level.clone());

            // Store updated conversation
            self.store_conversation(conversation.clone()).await;

            // Return crisis intervention response
            return Ok(ChatResponse {
                message: intervention.message,
                conversation_id: conversation.id,
                providers: None,
                crisis_resources: Some(intervention.crisis_resources),
                escalation_level,
                requires_human_intervention: intervention.escalate_immediately,
                safety_warning: Some("Crisis support resources provided".to_string()),
            });
        }

        // Normal processing - analyze user needs and find providers
        let search_criteria = self.provider_matcher.analyze_user_needs(&request.message).await;
        debug!("Search criteria: {:?}", search_criteria);

        // Find matching providers
        let provider_matches = self.provider_matcher.find_matches(&search_criteria, 3).await;

        // Generate response message
        let lang = &request.user_context.language_preference;
        let response_message = self.generate_response_message(&search_criteria, &provider_matches, &conversation, lang.as_str());

        // Validate the response for safety
        let user_risk_level = match conversation.escalation_level {
            EscalationLevel::Critical => RiskLevel::Critical,
            EscalationLevel::High => RiskLevel::High,
            EscalationLevel::Moderate => RiskLevel::Moderate,
            EscalationLevel::Low => RiskLevel::Low,
            EscalationLevel::None => RiskLevel::None,
        };

        if !self.safety_engine.validate_response(&response_message, user_risk_level) {
            error!("🚫 Response failed safety validation");
            return Ok(ChatResponse {
                message: "I apologize, but I need to connect you with a human counselor who can better assist you. Please contact the National Suicide Prevention Lifeline at 988 for immediate support.".to_string(),
                conversation_id: conversation.id,
                providers: None,
                crisis_resources: Some(CrisisResources::default()),
                escalation_level: EscalationLevel::High,
                requires_human_intervention: true,
                safety_warning: Some("Response safety validation failed".to_string()),
            });
        }

        // Add assistant response to conversation
        conversation.add_message(MessageRole::Assistant, response_message.clone());

        // Store updated conversation
        self.store_conversation(conversation.clone()).await;

        Ok(ChatResponse {
            message: response_message,
            conversation_id: conversation.id,
            providers: if provider_matches.is_empty() { None } else { Some(provider_matches) },
            crisis_resources: None,
            escalation_level: conversation.escalation_level,
            requires_human_intervention: false,
            safety_warning: None,
        })
    }

    async fn get_or_create_conversation(&self, conversation_id: Option<String>) -> Conversation {
        let conversations = self.conversations.read().await;

        match conversation_id {
            Some(id) => {
                if let Some(conversation) = conversations.get(&id) {
                    conversation.clone()
                } else {
                    drop(conversations);
                    let new_conversation = Conversation::new();
                    info!("📝 Created new conversation: {}", new_conversation.id);
                    new_conversation
                }
            }
            None => {
                let new_conversation = Conversation::new();
                info!("📝 Created new conversation: {}", new_conversation.id);
                new_conversation
            }
        }
    }

    async fn store_conversation(&self, conversation: Conversation) {
        let mut conversations = self.conversations.write().await;
        conversations.insert(conversation.id.clone(), conversation);
    }

    fn generate_response_message(
        &self, 
        criteria: &SearchCriteria, 
        matches: &[ProviderMatch],
        conversation: &Conversation,
        lang: &str
    ) -> String {
        if matches.is_empty() {
            return self.generate_no_matches_response(criteria, lang);
        }

        let mut response = if conversation.messages.len() <= 2 {
            // First interaction
            let mut intro = String::new();
            // Supportive, calming intro aligned with crisis-line best practices
            intro.push_str(&self.t(lang, "supportive_ack", "Thank you for reaching out. I'm here with you, and we'll take this one step at a time."));
            intro.push_str("\n");
            if criteria.crisis_support_needed {
                intro.push_str(&self.t(lang, "crisis_note", "If you feel in immediate danger, please call 988 (Suicide & Crisis Lifeline) or 911."));
                intro.push_str("\n");
            }
            if let Some(ref language) = criteria.language {
                intro.push_str(&format!("{} {}. ", self.t(lang, "language_focus", "I'll prioritize providers who speak"), language));
            }
            if criteria.telehealth_required {
                intro.push_str(&self.t(lang, "telehealth_focus", "I'll look for telehealth options for faster access."));
                intro.push_str(" ");
            }
            if criteria.sliding_scale_required {
                intro.push_str(&self.t(lang, "sliding_focus", "I'll prioritize sliding-scale or low-cost options."));
                intro.push_str(" ");
            }
            intro.push_str("\n\n");
            intro.push_str(&self.t(lang, "response_found_initial", "I understand you're looking for mental health support. Based on what you've shared, I found some professionals who might be able to help:\n\n"));
            intro
        } else {
            // Follow-up interaction
            self.t(lang, "response_found_followup", "Here are some mental health professionals I found that match what you're looking for:\n\n")
        };

        for (i, provider_match) in matches.iter().enumerate() {
            let provider = &provider_match.provider;
            let match_percentage = (provider_match.overall_score * 100.0) as u32;

            response.push_str(&format!(
                "**{}. {}** ({}% match)\n",
                i + 1,
                provider.clinic_name,
                match_percentage
            ));

            // Add provider details
            if let Some(first_name) = &provider.first_name {
                if let Some(last_name) = &provider.last_name {
                    response.push_str(&format!("👨‍⚕️ {} {}\n", first_name, last_name));
                }
            }

            response.push_str(&format!("📍 {}\n", provider.street_address));
            if let Some(mi) = provider_match.distance_miles {
                response.push_str(&format!("📏 {}\n", format_distance(mi)));
            }
            response.push_str(&format!("📞 {}\n", provider.phone));

            if !provider.specialty.is_empty() {
                response.push_str(&format!("{} {}\n", self.t(lang, "specializes_in", "🎯 Specializes in:"), provider.specialty.join(", ")));
            }

            if !provider.languages.is_empty() && provider.languages.len() > 1 {
                response.push_str(&format!("{} {}\n", self.t(lang, "languages", "🌍 Languages:"), provider.languages.join(", ")));
            }

            // Highlight key features
            let mut features = Vec::new();
            if provider.telehealth_available {
                features.push(self.t(lang, "telehealth", "💻 Telehealth available"));
            }
            if provider.sliding_scale {
                features.push(self.t(lang, "sliding_scale", "💰 Sliding scale fees"));
            }
            if provider.crisis_services {
                features.push(self.t(lang, "crisis_services", "🆘 Crisis services"));
            }

            if !features.is_empty() {
                response.push_str(&format!("{}\n", features.join(" • ")));
            }

            // Show why this is a good match
            if !provider_match.match_reasons.is_empty() {
                response.push_str(&format!("{} {}\n", self.t(lang, "good_match_because", "✨ Good match because:"), provider_match.match_reasons.join(", ")));
            }

            response.push_str("\n");
        }

        // Reference latest user message for context
        if let Some(msg) = conversation.get_latest_user_message() {
            response.push_str(&format!("{} \"{}\"\n\n", self.t(lang, "you_mentioned", "You mentioned:"), msg.content.chars().take(120).collect::<String>()));
        }

        // Add helpful closing
        response.push_str(&format!("**{}**\n", self.t(lang, "next_steps", "Next Steps:")));
        response.push_str(&format!("• {}\n", self.t(lang, "next_steps_call", "Call the provider directly to schedule an appointment")));
        response.push_str(&format!("• {}\n", self.t(lang, "next_steps_insurance", "Ask about insurance coverage and availability")));
        response.push_str(&format!("• {}\n\n", self.t(lang, "next_steps_consult", "Most providers offer a brief phone consultation to see if you're a good fit")));

        // Gentle reassurance
        response.push_str(&self.t(lang, "reassure", "You're not alone. If talking is hard right now, short steps are okay."));
        response.push_str("\n\n");

        response.push_str(&self.t(lang, "closing_question", "Would you like me to help you find more providers or answer any questions about these options?"));

        response
    }

    fn generate_no_matches_response(&self, criteria: &SearchCriteria, lang: &str) -> String {
        let mut response = self.t(lang, "no_matches_initial", "I understand you're looking for mental health support. While I couldn't find providers that exactly match your specific criteria, I can help you in other ways:\n\n");

        response.push_str(&format!("**{}**\n", self.t(lang, "immediate_options", "Immediate Options:")));
        response.push_str("• **National Suicide Prevention Lifeline: 988** - 24/7 free & confidential support\n");
        response.push_str("• **Crisis Text Line: Text HOME to 741741** - 24/7 text support\n");
        response.push_str("• **Cook County Crisis Line: 1-800-345-9049**\n\n");

        response.push_str(&format!("**{}**\n", self.t(lang, "finding_provider", "Finding the Right Provider:")));
        response.push_str(&format!("• {}\n", self.t(lang, "finding_provider_broaden", "Try broadening your search criteria (different specialties, areas, etc.)")));
        response.push_str(&format!("• {}\n", self.t(lang, "finding_provider_insurance", "Contact your insurance provider for in-network options")));
        response.push_str(&format!("• {}\n\n", self.t(lang, "finding_provider_telehealth", "Consider telehealth options to expand your choices")));

        if let Some(ref query) = criteria.query {
            response.push_str(&format!("{} \"{}\". ", self.t(lang, "you_mentioned", "You mentioned:"), query));
        }

        response.push_str(&self.t(lang, "no_matches_closing", "Would you like me to search with different criteria, or can I help you understand what types of mental health professionals might be best for your situation?"));

        response
    }

    fn t(&self, lang: &str, key: &str, default: &str) -> String {
        let mut translations = HashMap::new();
        let mut es = HashMap::new();
        es.insert("supportive_ack", "Gracias por comunicarte. Estoy aquí contigo; iremos paso a paso.");
        es.insert("crisis_note", "Si te sientes en peligro inmediato, por favor llama al 988 (Línea de Vida) o al 911.");
        es.insert("language_focus", "Priorizaré proveedores que hablen");
        es.insert("telehealth_focus", "Buscaré opciones de telemedicina para un acceso más rápido.");
        es.insert("sliding_focus", "Priorizaré opciones de escala móvil o bajo costo.");
        es.insert("reassure", "No estás solo/a. Si hablar es difícil ahora, pasos cortos están bien.");
        es.insert("response_found_initial", "Entiendo que estás buscando apoyo de salud mental. Basado en lo que has compartido, encontré algunos profesionales que podrían ayudarte:\n\n");
        es.insert("response_found_followup", "Aquí hay algunos profesionales de la salud mental que encontré que coinciden con lo que estás buscando:\n\n");
        es.insert("specializes_in", "🎯 Se especializa en:");
        es.insert("languages", "🌍 Idiomas:");
        es.insert("telehealth", "💻 Telemedicina disponible");
        es.insert("sliding_scale", "💰 Tarifas de escala móvil");
        es.insert("crisis_services", "🆘 Servicios de crisis");
        es.insert("good_match_because", "✨ Buena coincidencia porque:");
        es.insert("next_steps", "Próximos Pasos:");
        es.insert("next_steps_call", "Llama al proveedor directamente para programar una cita");
        es.insert("next_steps_insurance", "Pregunta sobre la cobertura del seguro y la disponibilidad");
        es.insert("next_steps_consult", "La mayoría de los proveedores ofrecen una breve consulta telefónica para ver si son una buena opción");
        es.insert("closing_question", "¿Te gustaría que te ayude a encontrar más proveedores o que responda alguna pregunta sobre estas opciones?");
        es.insert("no_matches_initial", "Entiendo que estás buscando apoyo de salud mental. Aunque no pude encontrar proveedores que coincidan exactamente con tus criterios específicos, puedo ayudarte de otras maneras:\n\n");
        es.insert("immediate_options", "Opciones Inmediatas:");
        es.insert("finding_provider", "Encontrar el Proveedor Adecuado:");
        es.insert("finding_provider_broaden", "Intenta ampliar tus criterios de búsqueda (diferentes especialidades, áreas, etc.)");
        es.insert("finding_provider_insurance", "Contacta a tu proveedor de seguros para opciones dentro de la red");
        es.insert("finding_provider_telehealth", "Considera opciones de telemedicina para ampliar tus opciones");
        es.insert("you_mentioned", "Mencionaste:");
        es.insert("no_matches_closing", "¿Te gustaría que busque con diferentes criterios, o puedo ayudarte a entender qué tipos de profesionales de la salud mental podrían ser los mejores para tu situación?");
        
        let mut fr = HashMap::new();
        fr.insert("supportive_ack", "Merci d'avoir pris contact. Je suis avec vous; avançons pas à pas.");
        fr.insert("crisis_note", "Si vous êtes en danger immédiat, appelez le 988 (Lifeline) ou le 911.");
        fr.insert("language_focus", "Je privilégierai les professionnels qui parlent");
        fr.insert("telehealth_focus", "Je chercherai des options de télésanté pour un accès plus rapide.");
        fr.insert("sliding_focus", "Je privilégierai des options à tarif dégressif ou faible coût.");
        fr.insert("reassure", "Vous n'êtes pas seul(e). Si c'est difficile de parler maintenant, des petits pas, c'est bien.");
        fr.insert("response_found_initial", "Je comprends que vous recherchez un soutien en santé mentale. D'après ce que vous avez partagé, j'ai trouvé des professionnels qui pourraient vous aider :\n\n");
        fr.insert("response_found_followup", "Voici quelques professionnels de la santé mentale que j'ai trouvés qui correspondent à ce que vous recherchez :\n\n");
        fr.insert("specializes_in", "🎯 Spécialisé en :");
        fr.insert("languages", "🌍 Langues :");
        fr.insert("telehealth", "💻 Télésanté disponible");
        fr.insert("sliding_scale", "💰 Tarifs dégressifs");
        fr.insert("crisis_services", "🆘 Services de crise");
        fr.insert("good_match_because", "✨ Bon jumelage parce que :");
        fr.insert("next_steps", "Prochaines Étapes :");
        fr.insert("next_steps_call", "Appelez directement le fournisseur pour prendre rendez-vous");
        fr.insert("next_steps_insurance", "Renseignez-vous sur la couverture d'assurance et la disponibilité");
        fr.insert("next_steps_consult", "La plupart des fournisseurs proposent une brève consultation téléphonique pour voir si vous êtes compatibles");
        fr.insert("closing_question", "Souhaitez-vous que je vous aide à trouver d'autres fournisseurs ou que je réponde à des questions sur ces options ?");
        fr.insert("no_matches_initial", "Je comprends que vous recherchez un soutien en santé mentale. Bien que je n'aie pas pu trouver de fournisseurs correspondant exactement à vos critères spécifiques, je peux vous aider d'autres manières :\n\n");
        fr.insert("immediate_options", "Options Immédiates :");
        fr.insert("finding_provider", "Trouver le Bon Fournisseur :");
        fr.insert("finding_provider_broaden", "Essayez d'élargir vos critères de recherche (différentes spécialités, régions, etc.)");
        fr.insert("finding_provider_insurance", "Contactez votre assureur pour les options du réseau");
        fr.insert("finding_provider_telehealth", "Envisagez les options de télésanté pour élargir vos choix");
        fr.insert("you_mentioned", "Vous avez mentionné :");
        fr.insert("no_matches_closing", "Souhaitez-vous que je recherche avec des critères différents, ou puis-je vous aider à comprendre quels types de professionnels de la santé mentale pourraient être les meilleurs pour votre situation ?");

        translations.insert("es", es);
        translations.insert("fr", fr);

        translations.get(lang)
            .and_then(|lang_map| lang_map.get(key))
            .map(|s| s.to_string())
            .unwrap_or_else(|| default.to_string())
    }

    pub async fn get_conversation_history(&self, conversation_id: &str) -> Option<Conversation> {
        let conversations = self.conversations.read().await;
        conversations.get(conversation_id).cloned()
    }

    pub async fn get_active_conversations(&self) -> Vec<String> {
        let conversations = self.conversations.read().await;
        conversations.keys().cloned().collect()
    }

    pub async fn cleanup_old_conversations(&self) {
        let mut conversations = self.conversations.write().await;
        let cutoff_time = chrono::Utc::now() - chrono::Duration::hours(24);

        conversations.retain(|_, conversation| conversation.updated_at > cutoff_time);

        info!("🧹 Cleaned up old conversations, {} remain", conversations.len());
    }
}
