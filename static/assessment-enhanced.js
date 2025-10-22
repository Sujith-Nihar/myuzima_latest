/**
 * Enhanced Assessment System with PHQ-9, DSM-5, and Special Populations Support
 * Features: Severity color coding, special populations intake, crisis detection
 */

class EnhancedAssessmentSystem {
    constructor() {
        this.currentAssessment = null;
        this.currentAssessmentId = null;
        this.currentQuestionIndex = 0;
        this.responses = {};
        this.specialPopulations = {};
        this.crisisDetected = false;
        this.sessionId = null;
        
        this.initializeEventListeners();
        this.loadAssessmentTypes();
    }

    initializeEventListeners() {
        // Assessment type selection
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('assessment-type-card')) {
                const assessmentType = e.target.dataset.type;
                this.startAssessment(assessmentType);
            }
        });

        // Question navigation
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('btn-prev')) {
                this.previousQuestion();
            } else if (e.target.classList.contains('btn-next')) {
                this.nextQuestion();
            } else if (e.target.classList.contains('btn-submit')) {
                this.submitAssessment();
            }
        });

        // Option selection
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('option-item')) {
                const questionId = e.target.closest('.assessment-question').dataset.questionId;
                const value = e.target.dataset.value;
                this.selectOption(questionId, value);
            }
        });

        // Special populations intake
        document.addEventListener('change', (e) => {
            if (e.target.classList.contains('population-checkbox')) {
                const population = e.target.value;
                const isChecked = e.target.checked;
                this.updateSpecialPopulation(population, isChecked);
            }
        });

        // Crisis resources
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('crisis-btn')) {
                const action = e.target.dataset.action;
                this.handleCrisisAction(action);
            }
        });
    }

    async loadAssessmentTypes() {
        try {
            const response = await fetch('/api/assessment/types');
            const types = await response.json();
            this.renderAssessmentTypes(types);
        } catch (error) {
            console.error('Error loading assessment types:', error);
            this.showError('Failed to load assessment types');
        }
    }

    renderAssessmentTypes(types) {
        const container = document.getElementById('assessment-types');
        if (!container) return;

        container.innerHTML = types.map(type => `
            <div class="assessment-type-card" data-type="${type.id}">
                <div class="type-icon">${type.icon}</div>
                <h3>${type.name}</h3>
                <p>${type.description}</p>
                <div class="type-details">
                    <span class="question-count">${type.question_count} questions</span>
                    <span class="duration">~${type.estimated_duration} minutes</span>
                </div>
            </div>
        `).join('');
    }

    async startAssessment(assessmentType) {
        try {
            const response = await fetch(`/api/assessment/form/${assessmentType}`);
            const assessment = await response.json();
            
            this.currentAssessment = assessment;
            this.currentAssessmentId = assessmentType;
            this.currentQuestionIndex = 0;
            this.responses = {};
            this.specialPopulations = {};
            this.crisisDetected = false;

            this.showAssessmentContainer();
            this.renderCurrentQuestion();
            this.updateProgress();
        } catch (error) {
            console.error('Error starting assessment:', error);
            this.showError('Failed to start assessment');
        }
    }

    showAssessmentContainer() {
        document.getElementById('assessment-types').style.display = 'none';
        document.getElementById('assessment-container').style.display = 'block';
        document.getElementById('assessment-results').style.display = 'none';
    }

    renderCurrentQuestion() {
        const question = this.currentAssessment.questions[this.currentQuestionIndex];
        const container = document.getElementById('assessment-questions');
        
        container.innerHTML = `
            <div class="assessment-question" data-question-id="${question.id}">
                <div class="question-header">
                    <h3>Question ${this.currentQuestionIndex + 1} of ${this.currentAssessment.questions.length}</h3>
                    <div class="question-category">${question.category}</div>
                </div>
                <div class="question-text">${question.text}</div>
                <div class="question-options">
                    ${question.options.map((option, index) => `
                        <div class="option-item ${this.responses[question.id] === option.value ? 'selected' : ''}" 
                             data-value="${option.value}">
                            <div class="option-value">${option.value}</div>
                            <div class="option-description">${option.description}</div>
                        </div>
                    `).join('')}
                </div>
            </div>
        `;

        this.updateNavigationButtons();
    }

    selectOption(questionId, value) {
        // Remove previous selection
        document.querySelectorAll('.option-item').forEach(item => {
            item.classList.remove('selected');
        });

        // Add selection to clicked item
        document.querySelector(`[data-value="${value}"]`).classList.add('selected');

        // Store response
        this.responses[questionId] = value;

        // Check for crisis indicators
        this.checkCrisisIndicators(questionId, value);

        // Enable next button
        this.updateNavigationButtons();
    }

    checkCrisisIndicators(questionId, value) {
        const crisisKeywords = ['suicide', 'self-harm', 'end my life', 'kill myself', 'not worth living'];
        const question = this.currentAssessment.questions.find(q => q.id === questionId);
        
        if (question && question.crisis_indicators && question.crisis_indicators.includes(value)) {
            this.crisisDetected = true;
            this.showCrisisResources();
        }
    }

    showCrisisResources() {
        const container = document.getElementById('crisis-resources-assessment');
        if (container) {
            container.style.display = 'block';
        }
    }

    updateNavigationButtons() {
        const prevBtn = document.querySelector('.btn-prev');
        const nextBtn = document.querySelector('.btn-next');
        const submitBtn = document.querySelector('.btn-submit');

        if (prevBtn) {
            prevBtn.style.display = this.currentQuestionIndex > 0 ? 'block' : 'none';
        }

        if (nextBtn) {
            const hasResponse = this.responses[this.currentAssessment.questions[this.currentQuestionIndex].id];
            nextBtn.style.display = hasResponse && this.currentQuestionIndex < this.currentAssessment.questions.length - 1 ? 'block' : 'none';
        }

        if (submitBtn) {
            const hasResponse = this.responses[this.currentAssessment.questions[this.currentQuestionIndex].id];
            submitBtn.style.display = hasResponse && this.currentQuestionIndex === this.currentAssessment.questions.length - 1 ? 'block' : 'none';
        }
    }

    previousQuestion() {
        if (this.currentQuestionIndex > 0) {
            this.currentQuestionIndex--;
            this.renderCurrentQuestion();
            this.updateProgress();
        }
    }

    nextQuestion() {
        if (this.currentQuestionIndex < this.currentAssessment.questions.length - 1) {
            this.currentQuestionIndex++;
            this.renderCurrentQuestion();
            this.updateProgress();
        }
    }

    updateProgress() {
        const progress = ((this.currentQuestionIndex + 1) / this.currentAssessment.questions.length) * 100;
        const progressFill = document.querySelector('.progress-fill');
        const progressText = document.querySelector('.progress-text');
        
        if (progressFill) {
            progressFill.style.width = `${progress}%`;
        }
        
        if (progressText) {
            progressText.textContent = `${this.currentQuestionIndex + 1} of ${this.currentAssessment.questions.length}`;
        }
    }

    updateSpecialPopulation(population, isChecked) {
        this.specialPopulations[population] = isChecked;
    }

    async submitAssessment() {
        try {
            // Ensure we have a session ID
            if (!this.sessionId) {
                this.sessionId = 'assessment_' + Date.now();
            }

            // Shape responses to match Rust enum AssessmentResponse
            const formattedResponses = {};
            for (const [questionId, value] of Object.entries(this.responses)) {
                const numeric = Number(value);
                if (Number.isFinite(numeric)) {
                    formattedResponses[questionId] = { Likert: numeric };
                } else if (typeof value === 'boolean') {
                    formattedResponses[questionId] = { Boolean: value };
                } else {
                    formattedResponses[questionId] = { Text: String(value) };
                }
            }

            const assessmentData = {
                conversation_id: this.sessionId,
                assessment_type: this.currentAssessmentId,
                responses: formattedResponses
            };

            console.log('Submitting assessment:', assessmentData);

            const response = await fetch('/api/assessment/submit', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify(assessmentData)
            });

            if (!response.ok) {
                const errorText = await response.text();
                console.error('Assessment submission failed:', response.status, errorText);
                this.showError(`Assessment submission failed: ${response.status}`);
                return;
            }

            const result = await response.json();
            console.log('Assessment result:', result);
            this.displayResults(result.result || result);
        } catch (error) {
            console.error('Error submitting assessment:', error);
            this.showError('Failed to submit assessment: ' + error.message);
        }
    }

    displayResults(result) {
        document.getElementById('assessment-container').style.display = 'none';
        document.getElementById('assessment-results').style.display = 'block';

        const resultsContainer = document.getElementById('results-content');
        resultsContainer.innerHTML = `
            <div class="results-header">
                <h2>Assessment Results</h2>
                <div class="severity-indicator severity-${result.score.severity_level.toLowerCase().replace(' ', '')}">
                    <span class="severity-color"></span>
                    <span class="severity-level">${result.score.severity_level}</span>
                </div>
            </div>

            <div class="score-section">
                <div class="score-display">
                    <span class="score-number">${result.score.total_score}</span>
                    <span class="score-max">/ ${result.score.max_possible_score}</span>
                </div>
            </div>

            <div class="interpretation-section">
                <h3>Interpretation</h3>
                <p>${result.interpretation}</p>
            </div>

            <div class="recommendations-section">
                <h3>Recommendations</h3>
                <ul>
                    ${result.recommendations.map(rec => `<li>${rec}</li>`).join('')}
                </ul>
            </div>

            ${result.specialties && result.specialties.length > 0 ? `
                <div class="specialties-section">
                    <h3>Suggested Specialties</h3>
                    <div class="specialty-tags">
                        ${result.specialties.map(specialty => `
                            <span class="specialty-tag">${specialty}</span>
                        `).join('')}
                    </div>
                </div>
            ` : ''}

            <div class="urgency-section">
                <div class="urgency-indicator urgency-${result.urgency_level.toLowerCase()}">
                    <div class="urgency-icon">${this.getUrgencyIcon(result.urgency_level)}</div>
                    <div class="urgency-content">
                        <div class="urgency-level">${result.urgency_level}</div>
                        <div class="urgency-description">${result.urgency_description}</div>
                    </div>
                </div>
            </div>

            <div class="results-actions">
                <button class="btn btn-primary" onclick="assessmentSystem.findProviders()">
                    Find Matching Providers
                </button>
                <button class="btn btn-outline" onclick="assessmentSystem.startSpecialPopulationsIntake()">
                    Special Populations Support
                </button>
                <button class="btn btn-outline" onclick="assessmentSystem.restartAssessment()">
                    Take Another Assessment
                </button>
            </div>
        `;

        // Show special populations intake if any are detected
        if (Object.keys(this.specialPopulations).some(pop => this.specialPopulations[pop])) {
            this.showSpecialPopulationsIntake();
        }
    }

    getUrgencyIcon(urgencyLevel) {
        const icons = {
            'Routine': '📅',
            'Priority': '⚡',
            'Urgent': '🚨',
            'Emergency': '🆘'
        };
        return icons[urgencyLevel] || '📅';
    }

    showSpecialPopulationsIntake() {
        const container = document.getElementById('special-populations-intake');
        if (container) {
            container.style.display = 'block';
        }
    }

    async findProviders() {
        try {
            // Start referral session
            const referralResponse = await fetch('/api/referral/start', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    conversation_id: this.sessionId || 'assessment_' + Date.now(),
                    user_id: null
                })
            });

            const referralData = await referralResponse.json();
            this.sessionId = referralData.session_id;

            // Redirect to directory with assessment filters
            window.location.href = '/directory?assessment=completed&session_id=' + this.sessionId;
        } catch (error) {
            console.error('Error finding providers:', error);
            this.showError('Failed to find providers');
        }
    }

    startSpecialPopulationsIntake() {
        this.showSpecialPopulationsIntake();
    }

    restartAssessment() {
        document.getElementById('assessment-results').style.display = 'none';
        document.getElementById('assessment-types').style.display = 'block';
        this.currentAssessment = null;
        this.currentQuestionIndex = 0;
        this.responses = {};
        this.specialPopulations = {};
        this.crisisDetected = false;
    }

    handleCrisisAction(action) {
        switch (action) {
            case 'call_988':
                window.location.href = 'tel:988';
                break;
            case 'call_911':
                window.location.href = 'tel:911';
                break;
            case 'crisis_text':
                window.location.href = 'sms:741741';
                break;
            case 'crisis_chat':
                window.open('https://suicidepreventionlifeline.org/chat/', '_blank');
                break;
        }
    }

    showError(message) {
        const toast = document.createElement('div');
        toast.className = 'toast-notification error';
        toast.textContent = message;
        document.body.appendChild(toast);

        setTimeout(() => {
            toast.remove();
        }, 5000);
    }

    showSuccess(message) {
        const toast = document.createElement('div');
        toast.className = 'toast-notification success';
        toast.textContent = message;
        document.body.appendChild(toast);

        setTimeout(() => {
            toast.remove();
        }, 3000);
    }
}

// Initialize the assessment system when the page loads
document.addEventListener('DOMContentLoaded', () => {
    window.assessmentSystem = new EnhancedAssessmentSystem();
});