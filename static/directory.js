// Mental Health Finder Directory JavaScript
class MentalHealthFinder {
    constructor() {
        this.conversationId = null;
        this.isTyping = false;
        this.providers = [];
        this.hasShownAssessments = false;
        this.animationObserver = null;

        this.initializeEventListeners();
        this.loadAllProviders();
        this.checkMedicalDeserts();
        this.initializeAnimations();
        this.addLoadingStates();
    }

    initializeEventListeners() {
        // Chat form submission
        const chatForm = document.getElementById('chat-form');
        if (chatForm) {
            chatForm.addEventListener('submit', (e) => {
                e.preventDefault();
                this.sendMessage();
            });
        }

        // Input event listeners
        const messageInput = document.getElementById('message-input');
        if (messageInput) {
            messageInput.addEventListener('input', () => this.toggleSendButton());
            messageInput.addEventListener('keydown', (e) => {
                if (e.key === 'Enter' && !e.shiftKey) {
                    e.preventDefault();
                    if (!this.isTyping && messageInput.value.trim()) {
                        this.sendMessage();
                    }
                }
            });
        }

        // Send button click listener
        const sendButton = document.getElementById('send-button');
        if (sendButton) {
            sendButton.addEventListener('click', (e) => {
                e.preventDefault();
                this.sendMessage();
            });
        }

        // Quick action buttons
        const quickActions = document.querySelectorAll('.quick-action');
        quickActions.forEach(button => {
            button.addEventListener('click', () => {
                const message = button.getAttribute('data-message');
                if (messageInput) {
                    messageInput.value = message;
                    this.toggleSendButton();
                    // Auto-send the message
                    setTimeout(() => {
                        this.sendMessage();
                    }, 100);
                }
            });
        });

        // Crisis banner continue button
        const crisisContinue = document.getElementById('crisis-continue');
        if (crisisContinue) {
            crisisContinue.addEventListener('click', () => {
                document.getElementById('crisis-banner').style.display = 'none';
            });
        }

        // Provider filters
        this.setupProviderFilters();
        
        // Language selector
        this.setupLanguageSelector();
    }

    setupProviderFilters() {
        const filters = [
            'specialty-filter',
            'insurance-filter', 
            'language-filter',
            'telehealth-filter',
            'sliding-scale-filter',
            'gender-filter',
            'race-filter',
            'sort-by'
        ];

        filters.forEach(filterId => {
            const filter = document.getElementById(filterId);
            if (filter) {
                filter.addEventListener('change', () => this.applyFilters());
            }
        });
    }

    setupLanguageSelector() {
        const langSelect = document.getElementById('lang-select');
        if (langSelect) {
            langSelect.addEventListener('change', (e) => {
                this.onLanguageChange(e.target.value);
            });
        }
    }

    onLanguageChange(newLanguage) {
        // Update interface elements that can be translated immediately
        this.updateInterfaceLanguage(newLanguage);
        
        // Show a message about the language change
        const languageNames = {
            'en': 'English',
            'es': 'Español', 
            'fr': 'Français'
        };
        
        const currentLang = languageNames[newLanguage] || newLanguage;
        this.addMessage(
            this.getTranslation(newLanguage, 'language_changed', `Language changed to ${currentLang}. New messages will be in this language.`), 
            'bot'
        );
    }

    updateInterfaceLanguage(lang) {
        // Update placeholder text
        const messageInput = document.getElementById('message-input');
        if (messageInput) {
            messageInput.placeholder = this.getTranslation(
                lang, 
                'input_placeholder', 
                'Tell me about your situation or what kind of support you\'re looking for...'
            );
        }

        // Update quick action buttons
        const quickActions = [
            { 
                selector: '[data-message*="anxious"]', 
                key: 'quick_anxiety', 
                default: '😰 Anxiety Support',
                message_key: 'quick_anxiety_message',
                message_default: "I'm feeling anxious and need help finding a therapist"
            },
            { 
                selector: '[data-message*="depression"]', 
                key: 'quick_depression', 
                default: '😔 Depression Help',
                message_key: 'quick_depression_message',
                message_default: "I'm looking for help with depression"
            },
            { 
                selector: '[data-message*="crisis"]', 
                key: 'quick_crisis', 
                default: '🚨 Crisis Support',
                message_key: 'quick_crisis_message',
                message_default: "I need crisis support right now"
            },
            { 
                selector: '[data-message*="Medicaid"]', 
                key: 'quick_affordable', 
                default: '💰 Affordable Care',
                message_key: 'quick_affordable_message',
                message_default: "I need a therapist who accepts Medicaid and speaks Spanish"
            },
            { 
                selector: '[data-message*="couples"]', 
                key: 'quick_couples', 
                default: '💑 Couples Therapy',
                message_key: 'quick_couples_message',
                message_default: "I need couples therapy that offers telehealth"
            },
            { 
                selector: '[data-message*="trauma"]', 
                key: 'quick_trauma', 
                default: '🛡️ Trauma Support',
                message_key: 'quick_trauma_message',
                message_default: "I need help with trauma and PTSD"
            }
        ];

        quickActions.forEach(action => {
            const button = document.querySelector(action.selector);
            if (button) {
                button.textContent = this.getTranslation(lang, action.key, action.default);
                button.setAttribute('data-message', this.getTranslation(lang, action.message_key, action.message_default));
            }
        });

        // Update typing indicator text
        const typingText = document.querySelector('#typing-indicator span:last-child');
        if (typingText) {
            typingText.textContent = this.getTranslation(
                lang, 
                'finding_support', 
                'Finding the best support for you...'
            );
        }
    }

    getTranslation(lang, key, defaultText) {
        const translations = {
            'es': {
                'language_changed': 'Idioma cambiado a Español. Los nuevos mensajes estarán en este idioma.',
                'input_placeholder': 'Cuéntame sobre tu situación o qué tipo de apoyo estás buscando...',
                'quick_anxiety': '😰 Apoyo para Ansiedad',
                'quick_depression': '😔 Ayuda para Depresión',
                'quick_crisis': '🚨 Apoyo de Crisis',
                'quick_affordable': '💰 Cuidado Asequible',
                'quick_couples': '💑 Terapia de Parejas',
                'quick_trauma': '🛡️ Apoyo para Trauma',
                'finding_support': 'Encontrando el mejor apoyo para ti...',
                'quick_anxiety_message': 'Me siento ansioso y necesito ayuda para encontrar un terapeuta',
                'quick_depression_message': 'Estoy buscando ayuda para la depresión',
                'quick_crisis_message': 'Necesito apoyo de crisis ahora mismo',
                'quick_affordable_message': 'Necesito un terapeuta que acepte Medicaid y hable español',
                'quick_couples_message': 'Necesito terapia de parejas que ofrezca telemedicina',
                'quick_trauma_message': 'Necesito ayuda con trauma y TEPT'
            },
            'fr': {
                'language_changed': 'Langue changée en Français. Les nouveaux messages seront dans cette langue.',
                'input_placeholder': 'Parlez-moi de votre situation ou du type de soutien que vous recherchez...',
                'quick_anxiety': '😰 Soutien Anxiété',
                'quick_depression': '😔 Aide Dépression',
                'quick_crisis': '🚨 Soutien de Crise',
                'quick_affordable': '💰 Soins Abordables',
                'quick_couples': '💑 Thérapie de Couple',
                'quick_trauma': '🛡️ Soutien Trauma',
                'finding_support': 'Trouver le meilleur soutien pour vous...',
                'quick_anxiety_message': 'Je me sens anxieux et j\'ai besoin d\'aide pour trouver un thérapeute',
                'quick_depression_message': 'Je cherche de l\'aide pour la dépression',
                'quick_crisis_message': 'J\'ai besoin d\'un soutien de crise maintenant',
                'quick_affordable_message': 'J\'ai besoin d\'un thérapeute qui accepte Medicaid et parle français',
                'quick_couples_message': 'J\'ai besoin d\'une thérapie de couple qui offre la télésanté',
                'quick_trauma_message': 'J\'ai besoin d\'aide avec le trauma et le SSPT'
            }
        };

        return translations[lang]?.[key] || defaultText;
    }

    async sendMessage() {
        const messageInput = document.getElementById('message-input');
        const message = messageInput.value.trim();

        if (!message || this.isTyping) return;

        // Add user message to chat
        this.addMessage(message, 'user');

        // Clear input
        messageInput.value = '';
        this.toggleSendButton();

        // Show typing indicator
        this.showTypingIndicator();

        try {
            const lang = document.getElementById('lang-select')?.value || 'en';
            const zipcode = document.getElementById('zipcode-input')?.value?.trim();
            
            // Include zipcode in message if provided
            let messageWithLocation = message;
            if (zipcode && /^\d{5}$/.test(zipcode)) {
                messageWithLocation = `${message} (My zip code is ${zipcode})`;
            }
            
            const response = await fetch('/api/chat', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    message: messageWithLocation,
                    conversation_id: this.conversationId,
                    user_context: {
                        location: zipcode || 'Chicago',
                        language_preference: lang,
                        previous_interactions: null
                    }
                })
            });

            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }

            const data = await response.json();

            this.hideTypingIndicator();

            if (data.error) {
                this.addMessage('Sorry, I encountered an error. Please try again or contact support.', 'bot', null, true);
                return;
            }

            // Update conversation ID
            this.conversationId = data.conversation_id;

            // Handle crisis situations
            if (data.escalation_level >= 3 || data.requires_human_intervention) {
                this.showCrisisBanner();
            }

        // Add bot response
        this.addMessage(data.message, 'bot', data.escalation_level >= 2);

            // Display provider recommendations
            if (data.providers && data.providers.length > 0) {
                this.displayProviderResults(data.providers);
                // Auto-apply language filter if the user message contains a language
                const msgLower = message.toLowerCase();
                const languageAliases = [
                    ['mandarin', 'chinese', '普通话', '國語', 'putonghua', 'guoyu'],
                    ['cantonese', 'chinese', '粤语', '粵語', 'guangdonghua'],
                    ['spanish', 'español', 'castellano'],
                    ['polish', 'polski'],
                    ['hindi', 'हिंदी'],
                    ['urdu', 'اردو'],
                    ['russian', 'русский', 'рус'],
                    ['tagalog', 'filipino'],
                    ['portuguese', 'português'],
                    ['arabic', 'العربية'],
                    ['korean', '한국어', '조선말'],
                    ['vietnamese', 'tiếng việt'],
                    ['french', 'français']
                ];
                for (const aliases of languageAliases) {
                    if (aliases.some(a => msgLower.includes(a))) {
                        const primary = aliases[0];
                        const langSelect = document.getElementById('language-filter');
                        if (langSelect) {
                            // Try to select the canonical option label that includes the alias
                            const options = Array.from(langSelect.options);
                            const match = options.find(o => (o.value || '').toLowerCase().includes(primary));
                            if (match) {
                                langSelect.value = match.value;
                                this.applyFilters();
                            }
                        }
                        break;
                    }
                }
            }

        // Show assessment options after first interaction (if no crisis)
        if (this.conversationId && data.escalation_level < 3 && !this.hasShownAssessments) {
            this.showAssessmentOptions();
            this.hasShownAssessments = true;
        }

        } catch (error) {
            console.error('Chat error:', error);
            this.hideTypingIndicator();
            this.addMessage('I\'m having trouble connecting right now. You didn\'t do anything wrong. Let\'s try again in a moment.', 'bot', null, true);
        }
    }

    addMessage(content, type, isCrisis = false, isError = false) {
        const messagesContainer = document.getElementById('chat-messages');
        if (!messagesContainer) {
            return;
        }
        const timestamp = new Date().toLocaleTimeString('en-US', {
            hour: '2-digit',
            minute: '2-digit'
        });

        const messageDiv = document.createElement('div');
        messageDiv.className = `message ${type}-message`;
        if (isCrisis) messageDiv.classList.add('crisis-message');
        if (isError) messageDiv.classList.add('error-message');

        // Convert markdown-style formatting to HTML
        const formattedContent = content
            .replace(/\n/g, '<br>')
            .replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>')
            .replace(/• /g, '• ');

        messageDiv.innerHTML = `
            <div class="message-content">
                <p>${formattedContent}</p>
            </div>
            <div class="message-time">${timestamp}</div>
        `;

        messagesContainer.appendChild(messageDiv);
        messageDiv.classList.add('fade-in');

        // Scroll to bottom
        messagesContainer.scrollTop = messagesContainer.scrollHeight;
    }

    showTypingIndicator() {
        this.isTyping = true;
        const indicator = document.getElementById('typing-indicator');
        if (indicator) {
            indicator.style.display = 'flex';
            indicator.scrollIntoView({ behavior: 'smooth' });
        }
    }

    hideTypingIndicator() {
        this.isTyping = false;
        const indicator = document.getElementById('typing-indicator');
        if (indicator) {
            indicator.style.display = 'none';
        }
    }

    toggleSendButton() {
        const messageInput = document.getElementById('message-input');
        const sendButton = document.getElementById('send-button');

        if (messageInput && sendButton) {
            const hasText = messageInput.value.trim().length > 0;
            sendButton.disabled = !hasText;
        }
    }

    showCrisisBanner() {
        const banner = document.getElementById('crisis-banner');
        if (banner) {
            banner.style.display = 'block';
            banner.scrollIntoView({ behavior: 'smooth' });
        }
    }

    displayProviderResults(providers) {
        const resultsSection = document.getElementById('provider-results');
        const providersList = document.getElementById('providers-list');
        const immediateHelp = document.getElementById('immediate-help');
        const viewResultsIndicator = document.getElementById('view-results-indicator');
        const viewResultsButton = document.getElementById('view-results-button');

        if (!resultsSection || !providersList) return;

        // Show immediate help resources when providers are displayed (but do not auto-scroll away from chat)
        if (immediateHelp) {
            immediateHelp.style.display = 'block';
            immediateHelp.classList.add('fade-in');
        }

        // Clear previous results
        providersList.innerHTML = '';

        // DEBUG: Log provider data to console
        console.log('📋 Provider data received:', providers);
        providers.forEach((match, index) => {
            console.log(`Provider ${index + 1}: ${match.provider.clinic_name} - Phone: "${match.provider.phone}"`);
        });

        providers.forEach((match, index) => {
            const provider = match.provider;
            const matchScore = Math.round(match.overall_score * 100);
            const phoneDigits = (provider.phone || '').replace(/\D/g, '');

            const providerCard = document.createElement('div');
            providerCard.className = 'provider-card fade-in';

            let featuresHTML = '';
            const features = [];
            if (provider.telehealth_available) features.push('💻 Telehealth');
            if (provider.sliding_scale) features.push('💰 Sliding Scale');
            if (provider.crisis_services) features.push('🆘 Crisis Services');

            if (features.length > 0) {
                featuresHTML = `<div class="provider-features">${features.map(f => `<span class="feature-tag">${f}</span>`).join('')}</div>`;
            }

            // Generate star rating HTML
            const starRating = provider.star_rating || 0;
            const reviewCount = provider.review_count || 0;
            const starsHTML = this.generateStarRatingHTML(starRating);
            
            // Distance display
            const distanceHTML = provider.distance_miles ? 
                `<div class="distance-info">
                    <span class="distance-icon">📍</span>
                    <span>${this.formatDistance(provider.distance_miles)} away</span>
                </div>` : '';

            // Generate urgency indicator based on match score
            const urgencyHTML = this.generateUrgencyIndicator(matchScore);

            providerCard.innerHTML = `
                <div class="provider-header">
                    <h3 class="provider-name">${provider.clinic_name}</h3>
                    <div class="match-score">${matchScore}% match</div>
                </div>
                ${urgencyHTML}

                ${provider.first_name && provider.last_name ? `<p class="provider-doctor">${provider.first_name} ${provider.last_name}</p>` : ''}
                
                ${starsHTML}
                ${distanceHTML}

                <div class="provider-details">
                    <div class="provider-detail">
                        <span class="detail-icon">📍</span>
                        <span>${provider.street_address}${match.distance_miles ? ` • ${this.formatDistance(match.distance_miles)}` : ''}</span>
                    </div>
                    ${(provider.phone && provider.phone.trim() && provider.phone !== '') ? `
                    <div class="provider-detail">
                        <span class="detail-icon">📞</span>
                        <span><a href="tel:${phoneDigits}" class="action-link">${provider.phone}</a></span>
                    </div>` : ''}
                    ${provider.website ? `
                    <div class="provider-detail">
                        <span class="detail-icon">🌐</span>
                        <span><a href="${provider.website}" target="_blank" rel="noopener" class="action-link">Visit Website</a></span>
                    </div>` : ''}
                    ${provider.email ? `
                    <div class="provider-detail">
                        <span class="detail-icon">✉️</span>
                        <span><a href="mailto:${provider.email}" class="action-link">${provider.email}</a></span>
                    </div>` : ''}
                    <div class="provider-detail">
                        <span class="detail-icon">🗺️</span>
                        <span><a href="https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(provider.clinic_name + ' ' + provider.street_address + ' Chicago IL')}" target="_blank" rel="noopener" class="action-link">View on Map</a></span>
                    </div>
                </div>

                ${provider.specialty && provider.specialty.length > 0 ? `
                <div class="provider-specialties">
                    <span class="detail-icon">🎯</span>
                    <span>${provider.specialty.join(', ')}</span>
                </div>` : ''}

                ${provider.languages && provider.languages.length > 1 ? `
                <div class="provider-languages">
                    <span class="detail-icon">🌍</span>
                    <span>${provider.languages.join(', ')}</span>
                </div>` : ''}

                ${featuresHTML}

                ${match.match_reasons && match.match_reasons.length > 0 ? `
                <div class="match-reasons">
                    ✨ Good match because: ${match.match_reasons.join(', ')}
                </div>` : ''}

                ${provider.availability_hours ? `
                <div class="provider-hours">
                    <span class="detail-icon">🕒</span>
                    <span>${provider.availability_hours}</span>
                </div>` : ''}

                <div class="provider-actions">
                    ${(provider.phone && provider.phone.trim() && provider.phone !== '') ? `
                    <a href="tel:${phoneDigits}" class="btn btn-primary btn-small">
                        📞 Call Now
                    </a>` : ''}
                    ${provider.website ? `
                    <a href="${provider.website}" target="_blank" rel="noopener" class="btn ${(provider.phone && provider.phone.trim()) ? 'btn-secondary' : 'btn-primary'} btn-small">
                        🌐 Visit Website
                    </a>` : ''}
                    ${this.getBookingButton(provider)}
                    ${(provider.phone && provider.phone.trim()) || provider.website || provider.email ? `
                    <button onclick="window.mentalHealthFinder.copyContactInfo('${provider.clinic_name.replace(/'/g, "\\'")}', '${provider.phone || ''}', '${provider.street_address.replace(/'/g, "\\'")}', '${provider.website || ''}');" class="btn btn-secondary btn-small">
                        📋 Copy Info
                    </button>` : ''}
                </div>
                
                ${this.getConnectionMethods(provider)}
            `;

            providersList.appendChild(providerCard);
        });

        resultsSection.style.display = 'block';
        // Do not auto-scroll to results; show a floating indicator instead
        if (viewResultsIndicator && viewResultsButton) {
            viewResultsIndicator.style.display = 'block';
            viewResultsButton.onclick = () => {
                resultsSection.scrollIntoView({ behavior: 'smooth' });
                // Hide after using once
                viewResultsIndicator.style.display = 'none';
            };
        }
    }

    async loadAllProviders() {
        try {
            const response = await fetch('/api/providers');
            const providers = await response.json();
            this.providers = providers;
        } catch (error) {
            console.error('Error loading providers:', error);
        }
    }


    formatDistance(miles) {
        if (miles < 1) {
            return `${(miles * 5280).toFixed(0)}ft`;
        } else if (miles < 10) {
            return `${miles.toFixed(1)} mi`;
        } else {
            return `${miles.toFixed(0)} mi`;
        }
    }

    generateUrgencyIndicator(matchScore) {
        let urgencyLevel, urgencyColor, urgencyIcon, urgencyText;
        
        if (matchScore >= 90) {
            urgencyLevel = 'excellent';
            urgencyColor = '#22c55e'; // Green
            urgencyIcon = '🟢';
            urgencyText = 'Excellent Match';
        } else if (matchScore >= 75) {
            urgencyLevel = 'good';
            urgencyColor = '#eab308'; // Yellow
            urgencyIcon = '🟡';
            urgencyText = 'Good Match';
        } else if (matchScore >= 60) {
            urgencyLevel = 'moderate';
            urgencyColor = '#f97316'; // Orange
            urgencyIcon = '🟠';
            urgencyText = 'Moderate Match';
        } else {
            urgencyLevel = 'low';
            urgencyColor = '#ef4444'; // Red
            urgencyIcon = '🔴';
            urgencyText = 'Limited Match';
        }
        
        return `
            <div class="urgency-indicator" style="background-color: ${urgencyColor}20; border-left: 4px solid ${urgencyColor}; padding: 8px 12px; margin: 8px 0; border-radius: 4px;">
                <span style="color: ${urgencyColor}; font-weight: 600; font-size: 0.9rem;">
                    ${urgencyIcon} ${urgencyText}
                </span>
            </div>
        `;
    }

    generateStarRatingHTML(rating) {
        if (!rating || rating === 0) return '';
        
        const fullStars = Math.floor(rating);
        const hasHalfStar = rating % 1 >= 0.5;
        const emptyStars = 5 - fullStars - (hasHalfStar ? 1 : 0);
        
        let starsHTML = '<div class="star-rating"><div class="stars">';
        
        // Full stars
        for (let i = 0; i < fullStars; i++) {
            starsHTML += '<span class="star">★</span>';
        }
        
        // Half star
        if (hasHalfStar) {
            starsHTML += '<span class="star">☆</span>';
        }
        
        // Empty stars
        for (let i = 0; i < emptyStars; i++) {
            starsHTML += '<span class="star empty">☆</span>';
        }
        
        starsHTML += `</div><span class="rating-text">${rating.toFixed(1)}</span></div>`;
        
        return starsHTML;
    }

    getBookingButton(provider) {
        // Check for known booking URLs based on provider name
        const bookingUrls = this.getKnownBookingUrls(provider);
        if (bookingUrls.length > 0) {
            return `<a href="${bookingUrls[0]}" target="_blank" rel="noopener" class="btn booking-btn btn-small">
                📅 Book Appointment
            </a>`;
        }
        
        // Check if it's a Psychology Today provider
        if (provider.website && provider.website.includes('psychologytoday.com')) {
            return `<a href="${provider.website}/contact" target="_blank" rel="noopener" class="btn booking-btn btn-small">
                📅 Contact via Psychology Today
            </a>`;
        }
        
        return '';
    }

    getKnownBookingUrls(provider) {
        const name = provider.clinic_name.toLowerCase();
        const bookingInfo = {
            'chicago department of public health': ['https://www.chicago.gov/city/en/depts/cdph/supp_info/behavioral-health/bh-appointment-request.html'],
            'northwestern medicine': ['https://www.nm.org/locations?service=mental-health-and-addiction'],
            'rush university': ['https://www.rush.edu/locations/find-rush-location'],
            'university of chicago medicine': ['https://www.uchicagomedicine.org/find-a-physician/specialty/psychiatry'],
            'howard brown health': ['https://howardbrown.org/service/mental-health-services/'],
            'thresholds': ['https://www.thresholds.org/get-help/'],
            'metropolitan family services': ['https://www.metrofamily.org/contact/'],
        };

        for (const [key, urls] of Object.entries(bookingInfo)) {
            if (name.includes(key) || key.includes(name)) {
                return urls;
            }
        }
        return [];
    }

    getConnectionMethods(provider) {
        let methods = [];
        
        // Known crisis lines
        const crisisLines = this.getKnownCrisisLines(provider);
        if (crisisLines.length > 0) {
            methods.push({
                icon: '🆘',
                text: 'Crisis Line Available',
                action: `<a href="tel:${crisisLines[0]}" class="contact-method-action">Call Crisis Line</a>`
            });
        }

        // Telehealth availability
        if (provider.telehealth_available) {
            const telehealthAction = provider.website
                ? `<button class="contact-method-action" onclick="window.open('${provider.website}', '_blank')">Visit Telehealth Site</button>`
                : `<button class="contact-method-action" onclick="alert('Contact provider about virtual appointment options.')">Ask About Virtual Appointments</button>`;
            methods.push({
                icon: '💻',
                text: 'Telehealth Available',
                action: telehealthAction
            });
        }

        // Walk-in hours
        const walkInInfo = this.getWalkInInfo(provider);
        if (walkInInfo) {
            methods.push({
                icon: '🚶',
                text: 'Walk-in Available',
                action: `<button class="contact-method-action" onclick="alert('Walk-in hours: ${walkInInfo}')">View Walk-in Hours</button>`
            });
        }

        // Online scheduling (requires website)
        if (this.hasOnlineScheduling(provider) && provider.website) {
            methods.push({
                icon: '📅',
                text: 'Online Scheduling',
                action: `<button class="contact-method-action" onclick="window.open('${provider.website}', '_blank')">Schedule Online</button>`
            });
        }

        if (methods.length === 0) return '';

        return `
            <div class="provider-contact-methods">
                ${methods.map(method => `
                    <div class="contact-method">
                        <div class="contact-method-icon">${method.icon}</div>
                        <div class="contact-method-text">${method.text}</div>
                        ${method.action}
                    </div>
                `).join('')}
            </div>
        `;
    }

    getKnownCrisisLines(provider) {
        const name = provider.clinic_name.toLowerCase();
        const crisisLines = {
            'chicago department of public health': ['3127479884'],
            'northwestern medicine': ['3126958622'],
            'rush university': ['3129427979'],
            'university of chicago medicine': ['7737023736'],
            'howard brown health': ['7733881600'],
            'thresholds': ['7737285900'],
            'nami chicago': ['3125630445'],
            'metropolitan family services': ['3129864000'],
        };

        for (const [key, numbers] of Object.entries(crisisLines)) {
            if (name.includes(key)) {
                return numbers;
            }
        }
        return [];
    }

    getWalkInInfo(provider) {
        const name = provider.clinic_name.toLowerCase();
        const walkInInfo = {
            'chicago department of public health': 'Mon-Fri 8am-5pm',
            'howard brown health': 'Walk-in hours available',
        };

        for (const [key, info] of Object.entries(walkInInfo)) {
            if (name.includes(key)) {
                return info;
            }
        }
        return null;
    }

    hasOnlineScheduling(provider) {
        const name = provider.clinic_name.toLowerCase();
        return name.includes('northwestern') || 
               name.includes('rush') || 
               name.includes('university of chicago');
    }

    applyFilters() {
        const specialtyFilter = document.getElementById('specialty-filter')?.value || '';
        const insuranceFilter = document.getElementById('insurance-filter')?.value || '';
        const languageFilter = document.getElementById('language-filter')?.value || '';
        const telehealthFilter = document.getElementById('telehealth-filter')?.checked || false;
        const slidingScaleFilter = document.getElementById('sliding-scale-filter')?.checked || false;
        const genderFilter = document.getElementById('gender-filter')?.value || '';
        const raceFilter = document.getElementById('race-filter')?.value || '';

        const providerCards = Array.from(document.querySelectorAll('#all-providers .provider-card'));

        // Compute a simple score per card using new data attributes and visible text
        const scored = providerCards.map((card) => {
            let shouldShow = true;
            let score = 0;

            // Text fields
            const specialtiesEl = card.querySelector('.provider-specialties span:last-child');
            const specialtiesText = specialtiesEl ? specialtiesEl.textContent.toLowerCase() : '';
            const languagesEl = card.querySelector('.provider-languages span:last-child');
            const languagesText = languagesEl ? languagesEl.textContent.toLowerCase() : '';

            // Data attributes (normalized to lower-case)
            const dataInsurance = (card.getAttribute('data-insurance') || '').toLowerCase();
            const dataGender = (card.getAttribute('data-gender') || '').toLowerCase();
            const dataRace = (card.getAttribute('data-race') || '').toLowerCase();
            const dataTelehealth = (card.getAttribute('data-telehealth') || 'false') === 'true';
            const dataSliding = (card.getAttribute('data-sliding') || 'false') === 'true';

            // Specialty filter
            if (specialtyFilter) {
                if (!specialtiesText.includes(specialtyFilter.toLowerCase())) {
                    shouldShow = false;
                } else {
                    score += 3; // strong match
                }
            }

            // Language filter
            if (shouldShow && languageFilter) {
                if (!languagesText.includes(languageFilter.toLowerCase())) {
                    shouldShow = false;
                } else {
                    score += 2;
                }
            }

            // Insurance filter (matches on pipe-delimited data-insurance)
            if (shouldShow && insuranceFilter) {
                if (!dataInsurance.includes(insuranceFilter.toLowerCase())) {
                    shouldShow = false;
                } else {
                    score += 2;
                }
            }

            // Telehealth
            if (shouldShow && telehealthFilter) {
                if (!dataTelehealth) {
                    shouldShow = false;
                } else {
                    score += 1;
                }
            }

            // Sliding scale
            if (shouldShow && slidingScaleFilter) {
                if (!dataSliding) {
                    shouldShow = false;
                } else {
                    score += 1;
                }
            }

            // Provider gender preference (string contains match is sufficient)
            if (shouldShow && genderFilter) {
                if (!(dataGender.includes(genderFilter.toLowerCase()) || dataGender === '')) {
                    shouldShow = false;
                } else if (dataGender.includes(genderFilter.toLowerCase())) {
                    score += 1;
                }
            }

            // Provider race/ethnicity preference
            if (shouldShow && raceFilter) {
                if (!(dataRace.includes(raceFilter.toLowerCase()) || dataRace === '')) {
                    shouldShow = false;
                } else if (dataRace.includes(raceFilter.toLowerCase())) {
                    score += 1;
                }
            }

            return { card, shouldShow, score };
        });

        // Apply visibility
        scored.forEach(({ card, shouldShow }) => {
            card.style.display = shouldShow ? 'block' : 'none';
        });

        // Sort visible cards
        const container = document.getElementById('all-providers');
        const visible = scored.filter(s => s.shouldShow);

        const sortBy = document.getElementById('sort-by')?.value || 'relevance';
        if (sortBy === 'name') {
            visible.sort((a, b) => {
                const an = a.card.querySelector('.provider-name')?.textContent?.toLowerCase() || '';
                const bn = b.card.querySelector('.provider-name')?.textContent?.toLowerCase() || '';
                return an.localeCompare(bn);
            });
        } else if (sortBy === 'language') {
            visible.sort((a, b) => {
                const al = (a.card.getAttribute('data-insurance') || '').split('|').length;
                const bl = (b.card.getAttribute('data-insurance') || '').split('|').length;
                return bl - al;
            });
        } else if (sortBy === 'telehealth') {
            visible.sort((a, b) => {
                const at = (a.card.getAttribute('data-telehealth') || 'false') === 'true' ? 1 : 0;
                const bt = (b.card.getAttribute('data-telehealth') || 'false') === 'true' ? 1 : 0;
                return bt - at;
            });
        } else if (sortBy === 'sliding') {
            visible.sort((a, b) => {
                const as = (a.card.getAttribute('data-sliding') || 'false') === 'true' ? 1 : 0;
                const bs = (b.card.getAttribute('data-sliding') || 'false') === 'true' ? 1 : 0;
                return bs - as;
            });
        } else {
            // relevance
            visible.sort((a, b) => b.score - a.score);
        }
        visible.forEach(({ card }) => container.appendChild(card));
    }

    copyContactInfo(clinicName, phone, address, website) {
        let contactInfo = `${clinicName}\n📍 ${address}`;
        if (phone && phone.trim()) {
            contactInfo += `\n📞 ${phone}`;
        }
        if (website && website.trim()) {
            contactInfo += `\n🌐 ${website}`;
        }
        
        if (navigator.clipboard && navigator.clipboard.writeText) {
            navigator.clipboard.writeText(contactInfo).then(() => {
                this.showToast('Contact information copied to clipboard! 📋');
            }).catch(() => {
                this.fallbackCopyText(contactInfo);
            });
        } else {
            this.fallbackCopyText(contactInfo);
        }
    }

    fallbackCopyText(text) {
        const textArea = document.createElement('textarea');
        textArea.value = text;
        textArea.style.position = 'fixed';
        textArea.style.left = '-999999px';
        textArea.style.top = '-999999px';
        document.body.appendChild(textArea);
        textArea.focus();
        textArea.select();
        
        try {
            document.execCommand('copy');
            this.showToast('Contact information copied! 📋');
        } catch (err) {
            this.showToast('Unable to copy. Please manually copy the information.');
        }
        
        document.body.removeChild(textArea);
    }

    showToast(message) {
        // Create or update toast element
        let toast = document.getElementById('toast-message');
        if (!toast) {
            toast = document.createElement('div');
            toast.id = 'toast-message';
            toast.className = 'toast-notification';
            document.body.appendChild(toast);
        }
        
        toast.textContent = message;
        toast.classList.add('show');
        
        setTimeout(() => {
            toast.classList.remove('show');
        }, 3000);
    }

    showAssessmentOptions() {
        // Pass conversation ID to assessment manager
        if (window.assessmentManager) {
            window.assessmentManager.setConversationId(this.conversationId);
            
            // Add assessment options to chat
            const assessmentHtml = window.assessmentManager.showAssessmentOptions();
            const messagesContainer = document.getElementById('chat-messages');
            
            const assessmentDiv = document.createElement('div');
            assessmentDiv.className = 'message bot-message assessment-message';
            assessmentDiv.innerHTML = `
                <div class="message-content">
                    ${assessmentHtml}
                </div>
                <div class="message-time">${new Date().toLocaleTimeString('en-US', {
                    hour: '2-digit',
                    minute: '2-digit'
                })}</div>
            `;
            
            messagesContainer.appendChild(assessmentDiv);
            assessmentDiv.classList.add('fade-in');
            
            // Scroll to bottom
            messagesContainer.scrollTop = messagesContainer.scrollHeight;
        }
    }
}

// Initialize the app when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    window.mentalHealthFinder = new MentalHealthFinder();
});

// Crisis detection for URL parameters
const urlParams = new URLSearchParams(window.location.search);
if (urlParams.get('crisis') === 'true') {
    document.getElementById('crisis-banner')?.style.setProperty('display', 'block');
}

// Admin function to trigger data enrichment
async function enrichProviderData() {
    const button = document.getElementById('enrich-data-btn');
    const status = document.getElementById('enrich-status');
    
    if (!button || !status) return;
    
    // Update UI to show loading state
    button.disabled = true;
    button.textContent = '🔄 Enriching Data...';
    status.textContent = 'Starting enrichment process... This may take several minutes.';
    status.style.color = '#3b82f6';
    
    try {
        const response = await fetch('/api/enrich', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            }
        });
        
        const result = await response.json();
        
        if (response.ok && result.success) {
            status.textContent = `✅ ${result.message}`;
            status.style.color = '#059669';
            
            // Reload providers after enrichment
            setTimeout(() => {
                window.location.reload();
            }, 3000);
        } else {
            throw new Error('Enrichment failed');
        }
    } catch (error) {
        console.error('Enrichment error:', error);
        status.textContent = '❌ Failed to enrich provider data. Check console for details.';
        status.style.color = '#dc2626';
    } finally {
        // Reset button
        setTimeout(() => {
            button.disabled = false;
            button.textContent = '🚀 Enrich Provider Data (Add Phone Numbers & Zocdoc)';
        }, 3000);
    }
}

// Debug function to analyze provider data
async function debugProviders() {
    const button = document.getElementById('debug-providers-btn');
    const results = document.getElementById('debug-results');
    
    if (!button || !results) return;
    
    button.disabled = true;
    button.textContent = '🔄 Analyzing...';
    results.style.display = 'block';
    results.innerHTML = 'Loading provider analysis...';
    
    try {
        const response = await fetch('/api/debug/providers');
        const data = await response.json();
        
        results.innerHTML = `
            <h4 style="margin: 0 0 10px 0; color: #1f2937;">📊 Provider Analysis</h4>
            <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: 10px; margin-bottom: 15px;">
                <div style="text-align: center; padding: 8px; background: white; border-radius: 4px;">
                    <div style="font-size: 1.3rem; font-weight: bold; color: #3b82f6;">${data.total_providers}</div>
                    <div style="font-size: 0.75rem; color: #6b7280;">Total Providers</div>
                </div>
                <div style="text-align: center; padding: 8px; background: white; border-radius: 4px;">
                    <div style="font-size: 1.3rem; font-weight: bold; color: #10b981;">${data.with_phone}</div>
                    <div style="font-size: 0.75rem; color: #6b7280;">With Phone</div>
                </div>
                <div style="text-align: center; padding: 8px; background: white; border-radius: 4px;">
                    <div style="font-size: 1.3rem; font-weight: bold; color: #8b5cf6;">${data.with_website}</div>
                    <div style="font-size: 0.75rem; color: #6b7280;">With Website</div>
                </div>
                <div style="text-align: center; padding: 8px; background: white; border-radius: 4px;">
                    <div style="font-size: 1.3rem; font-weight: bold; color: #059669;">${data.with_any_contact}</div>
                    <div style="font-size: 0.75rem; color: #6b7280;">Any Contact Info</div>
                </div>
            </div>
            
            ${data.samples_with_phone.length > 0 ? `
            <div style="margin-bottom: 15px;">
                <h5 style="margin: 0 0 8px 0; color: #10b981;">📞 Providers With Phone Numbers (Sample)</h5>
                ${data.samples_with_phone.map(p => `
                    <div style="padding: 5px; border-left: 3px solid #10b981; margin: 3px 0; padding-left: 10px; font-size: 0.85rem;">
                        <strong>${p.clinic_name}</strong> - ${p.phone}
                        ${p.website ? `<br><span style="color: #6b7280;">🌐 ${p.website}</span>` : ''}
                    </div>
                `).join('')}
            </div>
            ` : ''}
            
            ${data.samples_with_website && data.samples_with_website.length > 0 ? `
            <div style="margin-bottom: 15px;">
                <h5 style="margin: 0 0 8px 0; color: #8b5cf6;">🌐 Providers With Websites (Sample)</h5>
                ${data.samples_with_website.map(p => `
                    <div style="padding: 5px; border-left: 3px solid #8b5cf6; margin: 3px 0; padding-left: 10px; font-size: 0.85rem;">
                        <strong>${p.clinic_name}</strong><br>
                        <span style="color: #6b7280;">🌐 ${p.website}</span>
                    </div>
                `).join('')}
            </div>
            ` : ''}
            
            ${data.samples_without_phone.length > 0 ? `
            <div>
                <h5 style="margin: 0 0 8px 0; color: #dc2626;">❌ Providers Missing Phone Numbers (Sample)</h5>
                ${data.samples_without_phone.map(p => `
                    <div style="padding: 5px; border-left: 3px solid #dc2626; margin: 3px 0; padding-left: 10px; font-size: 0.85rem;">
                        <strong>${p.clinic_name}</strong> - ${p.street_address}
                        ${p.website ? `<br><span style="color: #6b7280;">🌐 ${p.website}</span>` : ''}
                    </div>
                `).join('')}
            </div>
            ` : ''}
            
            ${(data.without_phone > 0 || data.without_website > 0) ? `
            <div style="margin-top: 15px; padding: 10px; background: #fef3c7; border-left: 4px solid #f59e0b; border-radius: 4px;">
                <p style="margin: 0; font-size: 0.85rem; color: #92400e;">
                    💡 <strong>Next Steps:</strong> Click "Enrich Provider Data" to automatically find missing phone numbers and websites using our multi-source lookup system.
                    <br><br>📊 <strong>Current Coverage:</strong>
                    <br>• Phone numbers: ${data.with_phone}/${data.total_providers} (${Math.round(data.with_phone/data.total_providers*100)}%)
                    <br>• Websites: ${data.with_website}/${data.total_providers} (${Math.round(data.with_website/data.total_providers*100)}%)
                    <br>• Any contact: ${data.with_any_contact}/${data.total_providers} (${Math.round(data.with_any_contact/data.total_providers*100)}%)
                </p>
            </div>
            ` : `
            <div style="margin-top: 15px; padding: 10px; background: #d1fae5; border-left: 4px solid #10b981; border-radius: 4px;">
                <p style="margin: 0; font-size: 0.85rem; color: #065f46;">
                    🎉 <strong>Excellent!</strong> All providers have complete contact information available.
                </p>
            </div>
            `}
        `;
        
    } catch (error) {
        console.error('Debug error:', error);
        results.innerHTML = `
            <div style="color: #dc2626;">
                ❌ Failed to load debug information. Check console for details.
            </div>
        `;
    } finally {
        button.disabled = false;
        button.textContent = '🔍 Debug Provider Data';
    }
}

// Medical Deserts functionality
async function checkMedicalDeserts() {
    const zipcodeInput = document.getElementById('zipcode-input');
    if (!zipcodeInput || !zipcodeInput.value.trim()) {
        return; // No zipcode provided
    }

    const zipcode = zipcodeInput.value.trim();
    if (!/^\d{5}$/.test(zipcode)) {
        return; // Invalid zipcode format
    }

    try {
        const response = await fetch(`/api/medical-deserts/check/${zipcode}`);
        const data = await response.json();

        if (data.in_desert) {
            showMedicalDesertNotification(data);
        }
    } catch (error) {
        console.error('Error checking medical deserts:', error);
    }
}

function showMedicalDesertNotification(data) {
    // Check if notification already shown for this session
    const notificationKey = `desert_notification_${data.desert.id}`;
    if (sessionStorage.getItem(notificationKey)) {
        return; // Already shown
    }

    // Create notification banner
    const notification = document.createElement('div');
    notification.className = 'medical-desert-notification';
    notification.innerHTML = `
        <div class="desert-notification-content">
            <div class="desert-notification-header">
                <h3>🏜️ Medical Desert Alert</h3>
                <button class="close-desert-notification" onclick="closeMedicalDesertNotification(this)">&times;</button>
            </div>
            <div class="desert-notification-body">
                <p><strong>${data.warning_message}</strong></p>
                <div class="desert-recommendations">
                    <h4>💡 Recommendations:</h4>
                    <ul>
                        ${data.recommendations.map(rec => `<li>${rec}</li>`).join('')}
                    </ul>
                </div>
                <div class="desert-actions">
                    <button class="btn btn-primary btn-small" onclick="findTelehealthProviders()">
                        🔍 Find Telehealth Providers
                    </button>
                    <button class="btn btn-secondary btn-small" onclick="closeMedicalDesertNotification(this)">
                        Dismiss
                    </button>
                </div>
            </div>
        </div>
    `;

    // Insert at the top of the main content
    const main = document.querySelector('.main');
    if (main) {
        main.insertBefore(notification, main.firstChild);
    }

    // Mark as shown
    sessionStorage.setItem(notificationKey, 'true');

    // Auto-dismiss after 30 seconds
    setTimeout(() => {
        if (notification.parentNode) {
            notification.remove();
        }
    }, 30000);
}

function closeMedicalDesertNotification(button) {
    const notification = button.closest('.medical-desert-notification');
    if (notification) {
        notification.remove();
    }
}

function findTelehealthProviders() {
    // Add telehealth filter and search
    const messageInput = document.getElementById('message-input');
    if (messageInput) {
        messageInput.value = 'I need telehealth mental health providers due to being in a medical desert area.';
        if (window.mentalHealthFinder) {
            window.mentalHealthFinder.sendMessage();
        }
    }
    
    // Close the notification
    const notification = document.querySelector('.medical-desert-notification');
    if (notification) {
        notification.remove();
    }
}

// Initialize animations and modern enhancements
initializeAnimations() {
    // Intersection Observer for scroll animations
    this.animationObserver = new IntersectionObserver((entries) => {
        entries.forEach(entry => {
            if (entry.isIntersecting) {
                entry.target.classList.add('animate-in');
            }
        });
    }, {
        threshold: 0.1,
        rootMargin: '0px 0px -50px 0px'
    });

    // Observe elements for animation
    const animatedElements = document.querySelectorAll('.provider-card, .feature-card, .resource-card');
    animatedElements.forEach(el => {
        this.animationObserver.observe(el);
    });
}

// Add loading states and modern UX enhancements
addLoadingStates() {
    // Add loading state to buttons
    const buttons = document.querySelectorAll('.btn');
    buttons.forEach(btn => {
        btn.addEventListener('click', function() {
            if (!this.disabled) {
                this.classList.add('loading');
                setTimeout(() => {
                    this.classList.remove('loading');
                }, 1000);
            }
        });
    });

    // Add smooth scrolling to anchor links
    const anchorLinks = document.querySelectorAll('a[href^="#"]');
    anchorLinks.forEach(link => {
        link.addEventListener('click', function(e) {
            e.preventDefault();
            const target = document.querySelector(this.getAttribute('href'));
            if (target) {
                target.scrollIntoView({
                    behavior: 'smooth',
                    block: 'start'
                });
            }
        });
    });

    // Add keyboard navigation improvements
    document.addEventListener('keydown', (e) => {
        // Escape key to close modals/notifications
        if (e.key === 'Escape') {
            const modals = document.querySelectorAll('.modal, .notification');
            modals.forEach(modal => {
                if (modal.style.display !== 'none') {
                    modal.style.display = 'none';
                }
            });
        }
    });

    // Add focus management for accessibility
    const focusableElements = document.querySelectorAll('button, a, input, textarea, select');
    focusableElements.forEach(el => {
        el.addEventListener('focus', function() {
            this.classList.add('focused');
        });
        el.addEventListener('blur', function() {
            this.classList.remove('focused');
        });
    });
}

// Enhanced error handling with user-friendly messages
showError(message, type = 'error') {
    const errorContainer = document.getElementById('error-container') || this.createErrorContainer();
    
    const errorElement = document.createElement('div');
    errorElement.className = `error-message error-${type}`;
    errorElement.innerHTML = `
        <div class="error-content">
            <span class="error-icon">${type === 'error' ? '⚠️' : 'ℹ️'}</span>
            <span class="error-text">${message}</span>
            <button class="error-close" onclick="this.parentElement.parentElement.remove()">×</button>
        </div>
    `;
    
    errorContainer.appendChild(errorElement);
    
    // Auto-remove after 5 seconds
    setTimeout(() => {
        if (errorElement.parentNode) {
            errorElement.remove();
        }
    }, 5000);
}

createErrorContainer() {
    const container = document.createElement('div');
    container.id = 'error-container';
    container.style.cssText = `
        position: fixed;
        top: 20px;
        right: 20px;
        z-index: 1000;
        max-width: 400px;
    `;
    document.body.appendChild(container);
    return container;
}

// Enhanced success feedback
showSuccess(message) {
    const successElement = document.createElement('div');
    successElement.className = 'success-message';
    successElement.innerHTML = `
        <div class="success-content">
            <span class="success-icon">✅</span>
            <span class="success-text">${message}</span>
        </div>
    `;
    
    const container = document.getElementById('error-container') || this.createErrorContainer();
    container.appendChild(successElement);
    
    setTimeout(() => {
        if (successElement.parentNode) {
            successElement.remove();
        }
    }, 3000);
}

// Performance optimization: Debounce search input
debounce(func, wait) {
    let timeout;
    return function executedFunction(...args) {
        const later = () => {
            clearTimeout(timeout);
            func(...args);
        };
        clearTimeout(timeout);
        timeout = setTimeout(later, wait);
    };
}

// Enhanced provider filtering with debounced search
enhancedProviderFilter() {
    const searchInput = document.getElementById('provider-search');
    if (searchInput) {
        const debouncedSearch = this.debounce((query) => {
            this.filterProviders(query);
        }, 300);
        
        searchInput.addEventListener('input', (e) => {
            debouncedSearch(e.target.value);
        });
    }
}

// Initialize the application when DOM is loaded
document.addEventListener('DOMContentLoaded', function() {
    // Initialize the main application
    window.mentalHealthFinder = new MentalHealthFinder();
    
    // Make it globally available for debugging
    console.log('Mental Health Finder initialized');
});