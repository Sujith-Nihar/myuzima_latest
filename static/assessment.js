// Mental Health Assessment Forms
class AssessmentManager {
    constructor() {
        this.currentAssessment = null;
        this.currentQuestionIndex = 0;
        this.responses = {};
        this.conversationId = null;
        
        this.initializeEventListeners();
    }

    initializeEventListeners() {
        // Assessment selection buttons
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('start-assessment-btn')) {
                const assessmentType = e.target.getAttribute('data-assessment');
                this.startAssessment(assessmentType);
            }
            
            if (e.target.classList.contains('assessment-next-btn')) {
                this.nextQuestion();
            }
            
            if (e.target.classList.contains('assessment-prev-btn')) {
                this.previousQuestion();
            }
            
            if (e.target.classList.contains('assessment-submit-btn')) {
                this.submitAssessment();
            }
            
            if (e.target.classList.contains('close-assessment-btn')) {
                this.closeAssessment();
            }
        });

        // Response selection
        document.addEventListener('change', (e) => {
            if (e.target.name && e.target.name.startsWith('assessment_')) {
                this.recordResponse(e.target.name, e.target.value);
            }
        });
    }

    async startAssessment(assessmentType) {
        try {
            // Get the assessment form structure
            const response = await fetch(`/api/assessment/form/${assessmentType}`);
            const assessmentData = await response.json();
            
            this.currentAssessment = {
                type: assessmentType,
                data: assessmentData,
                totalQuestions: this.getTotalQuestions(assessmentData)
            };
            
            this.currentQuestionIndex = 0;
            this.responses = {};
            
            this.showAssessmentModal();
            this.renderCurrentQuestion();
            
        } catch (error) {
            console.error('Error starting assessment:', error);
            this.showError('Failed to load assessment. Please try again.');
        }
    }

    getTotalQuestions(assessmentData) {
        if (assessmentData.questions) {
            return assessmentData.questions.length;
        } else if (assessmentData.domains) {
            return assessmentData.domains.reduce((total, domain) => total + domain.questions.length, 0);
        }
        return 0;
    }

    showAssessmentModal() {
        const modal = document.getElementById('assessment-modal') || this.createAssessmentModal();
        modal.style.display = 'block';
        document.body.style.overflow = 'hidden';
    }

    createAssessmentModal() {
        const modal = document.createElement('div');
        modal.id = 'assessment-modal';
        modal.className = 'assessment-modal';
        modal.innerHTML = `
            <div class="assessment-modal-content">
                <div class="assessment-header">
                    <h2 id="assessment-title"></h2>
                    <button class="close-assessment-btn">&times;</button>
                </div>
                <div class="assessment-progress">
                    <div class="progress-bar">
                        <div class="progress-fill" id="assessment-progress-fill"></div>
                    </div>
                    <span class="progress-text" id="assessment-progress-text">Question 1 of 9</span>
                </div>
                <div class="assessment-body">
                    <div id="assessment-question-container">
                        <!-- Question content will be inserted here -->
                    </div>
                </div>
                <div class="assessment-footer">
                    <button class="btn btn-secondary assessment-prev-btn" id="assessment-prev" disabled>Previous</button>
                    <button class="btn btn-primary assessment-next-btn" id="assessment-next">Next</button>
                    <button class="btn btn-primary assessment-submit-btn" id="assessment-submit" style="display: none;">Submit Assessment</button>
                </div>
            </div>
        `;
        
        document.body.appendChild(modal);
        return modal;
    }

    renderCurrentQuestion() {
        if (!this.currentAssessment) return;

        const { type, data } = this.currentAssessment;
        let question, questionIndex;

        // Get current question based on assessment type
        if (data.questions) {
            // PHQ-9, GAD-7 format
            question = data.questions[this.currentQuestionIndex];
            questionIndex = this.currentQuestionIndex;
        } else if (data.domains) {
            // DSM-5 format
            let totalQuestions = 0;
            let currentQuestion = null;
            let currentDomain = null;
            
            for (const domain of data.domains) {
                if (this.currentQuestionIndex < totalQuestions + domain.questions.length) {
                    currentQuestion = domain.questions[this.currentQuestionIndex - totalQuestions];
                    currentDomain = domain;
                    break;
                }
                totalQuestions += domain.questions.length;
            }
            
            question = currentQuestion;
            questionIndex = this.currentQuestionIndex;
            
            if (currentDomain) {
                question.domain = currentDomain;
            }
        }

        if (!question) return;

        // Update title
        const title = document.getElementById('assessment-title');
        const assessmentNames = {
            'PHQ9': 'PHQ-9 Depression Screening',
            'GAD7': 'GAD-7 Anxiety Screening',
            'DSM5Level1': 'DSM-5 Mental Health Screening'
        };
        title.textContent = assessmentNames[type] || type;

        // Update progress
        this.updateProgress();

        // Render question
        const container = document.getElementById('assessment-question-container');
        container.innerHTML = this.renderQuestion(question, questionIndex);

        // Update navigation buttons
        this.updateNavigationButtons();
    }

    renderQuestion(question, index) {
        let html = '';
        
        // Add domain header for DSM-5
        if (question.domain) {
            html += `
                <div class="assessment-domain">
                    <h3>${question.domain.name}</h3>
                    <p class="domain-description">${question.domain.description}</p>
                </div>
            `;
        }

        html += `
            <div class="assessment-question">
                <h4 class="question-text">
                    ${index + 1}. Over the last 2 weeks, how often have you been bothered by ${question.text.toLowerCase()}?
                </h4>
                <div class="question-options">
        `;

        // Render scale options
        question.scale.forEach(option => {
            const isChecked = this.responses[question.id] == option.value ? 'checked' : '';
            html += `
                <label class="assessment-option">
                    <input type="radio" 
                           name="assessment_${question.id}" 
                           value="${option.value}" 
                           ${isChecked}>
                    <span class="option-label">
                        <strong>${option.label}</strong>
                        <span class="option-description">${option.description}</span>
                    </span>
                </label>
            `;
        });

        html += `
                </div>
            </div>
        `;

        return html;
    }

    updateProgress() {
        const progressFill = document.getElementById('assessment-progress-fill');
        const progressText = document.getElementById('assessment-progress-text');
        
        const progress = ((this.currentQuestionIndex + 1) / this.currentAssessment.totalQuestions) * 100;
        progressFill.style.width = `${progress}%`;
        progressText.textContent = `Question ${this.currentQuestionIndex + 1} of ${this.currentAssessment.totalQuestions}`;
    }

    updateNavigationButtons() {
        const prevBtn = document.getElementById('assessment-prev');
        const nextBtn = document.getElementById('assessment-next');
        const submitBtn = document.getElementById('assessment-submit');

        prevBtn.disabled = this.currentQuestionIndex === 0;
        
        const isLastQuestion = this.currentQuestionIndex === this.currentAssessment.totalQuestions - 1;
        if (isLastQuestion) {
            nextBtn.style.display = 'none';
            submitBtn.style.display = 'inline-block';
        } else {
            nextBtn.style.display = 'inline-block';
            submitBtn.style.display = 'none';
        }
    }

    recordResponse(questionName, value) {
        const questionId = questionName.replace('assessment_', '');
        this.responses[questionId] = parseInt(value);
    }

    nextQuestion() {
        if (this.currentQuestionIndex < this.currentAssessment.totalQuestions - 1) {
            this.currentQuestionIndex++;
            this.renderCurrentQuestion();
        }
    }

    previousQuestion() {
        if (this.currentQuestionIndex > 0) {
            this.currentQuestionIndex--;
            this.renderCurrentQuestion();
        }
    }

    async submitAssessment() {
        try {
            const submitBtn = document.getElementById('assessment-submit');
            submitBtn.disabled = true;
            submitBtn.textContent = 'Processing...';

            const requestData = {
                conversation_id: this.conversationId || 'anonymous',
                assessment_type: this.currentAssessment.type,
                responses: Object.fromEntries(
                    Object.entries(this.responses).map(([key, value]) => [key, { Likert: value }])
                )
            };

            const response = await fetch('/api/assessment/submit', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify(requestData)
            });

            const result = await response.json();
            
            if (response.ok) {
                this.showResults(result);
            } else {
                throw new Error(result.error || 'Failed to submit assessment');
            }

        } catch (error) {
            console.error('Error submitting assessment:', error);
            this.showError('Failed to submit assessment. Please try again.');
            
            const submitBtn = document.getElementById('assessment-submit');
            submitBtn.disabled = false;
            submitBtn.textContent = 'Submit Assessment';
        }
    }

    showResults(result) {
        const container = document.getElementById('assessment-question-container');
        const footer = document.querySelector('.assessment-footer');
        
        const severityColors = {
            'Minimal': '#22c55e',
            'Mild': '#eab308', 
            'Moderate': '#f97316',
            'ModeratelySevere': '#ef4444',
            'Severe': '#dc2626',
            'VeryHigh': '#991b1b'
        };

        const urgencyColors = {
            'Routine': '#22c55e',
            'Priority': '#eab308',
            'Urgent': '#f97316', 
            'Emergency': '#dc2626'
        };

        container.innerHTML = `
            <div class="assessment-results">
                <h3>📊 Assessment Results</h3>
                
                <div class="result-score">
                    <div class="score-display">
                        <span class="score-number">${result.score.raw_score}</span>
                        <span class="score-max">/ ${result.score.max_possible}</span>
                    </div>
                    <div class="severity-level" style="color: ${severityColors[result.score.severity_level] || '#6b7280'}">
                        ${result.score.severity_level} Level
                    </div>
                </div>

                <div class="result-interpretation">
                    <h4>📋 Interpretation</h4>
                    <p>${result.interpretation}</p>
                </div>

                <div class="result-recommendations">
                    <h4>💡 Recommendations</h4>
                    <ul>
                        ${result.recommendations.map(rec => `<li>${rec}</li>`).join('')}
                    </ul>
                </div>

                <div class="result-specialties">
                    <h4>🎯 Suggested Specialties</h4>
                    <div class="specialty-tags">
                        ${result.suggested_specialties.map(spec => `<span class="specialty-tag">${spec}</span>`).join('')}
                    </div>
                </div>

                <div class="result-urgency">
                    <h4>⏰ Recommended Timeline</h4>
                    <div class="urgency-level" style="color: ${urgencyColors[result.urgency_level] || '#6b7280'}">
                        <strong>${result.urgency_level}</strong>
                        ${this.getUrgencyDescription(result.urgency_level)}
                    </div>
                </div>

                <div class="result-disclaimer">
                    <p><strong>Important:</strong> This assessment is a screening tool and not a diagnostic instrument. Please consult with a qualified mental health professional for proper evaluation and treatment recommendations.</p>
                </div>
            </div>
        `;

        footer.innerHTML = `
            <button class="btn btn-primary" onclick="assessmentManager.findProviders('${result.suggested_specialties.join(',')}')">
                Find Mental Health Providers
            </button>
            <button class="btn btn-secondary close-assessment-btn">Close</button>
        `;
    }

    getUrgencyDescription(urgencyLevel) {
        const descriptions = {
            'Routine': '- Schedule within 2-4 weeks',
            'Priority': '- Schedule within 1-2 weeks', 
            'Urgent': '- Schedule within 2-3 days',
            'Emergency': '- Seek immediate attention'
        };
        return descriptions[urgencyLevel] || '';
    }

    async findProviders(specialties) {
        this.closeAssessment();
        
        // Store the last assessment result for provider matching
        if (this.lastAssessmentResult) {
            // Send a message indicating we're finding providers based on assessment
            if (window.mentalHealthFinder) {
                const searchMessage = `Based on my assessment results, please find providers who can help with ${specialties}.`;
                const messageInput = document.getElementById('message-input');
                if (messageInput) {
                    messageInput.value = searchMessage;
                    window.mentalHealthFinder.sendMessage();
                }
            }
        } else {
            // Fallback to regular search
            if (window.mentalHealthFinder) {
                const searchMessage = `I completed a mental health assessment and would like to find providers specializing in: ${specialties}`;
                const messageInput = document.getElementById('message-input');
                if (messageInput) {
                    messageInput.value = searchMessage;
                    window.mentalHealthFinder.sendMessage();
                }
            }
        }
    }

    closeAssessment() {
        const modal = document.getElementById('assessment-modal');
        if (modal) {
            modal.style.display = 'none';
            document.body.style.overflow = 'auto';
        }
        
        this.currentAssessment = null;
        this.currentQuestionIndex = 0;
        this.responses = {};
    }

    showError(message) {
        // You could implement a toast notification system here
        alert(message);
    }

    setConversationId(conversationId) {
        this.conversationId = conversationId;
    }

    // Method to show assessment options
    showAssessmentOptions() {
        const assessmentHtml = `
            <div class="assessment-options">
                <h3>📋 Optional Mental Health Assessments</h3>
                <p>These standardized assessments can help us better understand your needs and find the most appropriate care.</p>
                
                <div class="assessment-cards">
                    <div class="assessment-card">
                        <h4>PHQ-9</h4>
                        <p>Depression screening questionnaire (9 questions, ~3 minutes)</p>
                        <button class="btn btn-outline start-assessment-btn" data-assessment="PHQ9">
                            Start PHQ-9
                        </button>
                    </div>
                    
                    <div class="assessment-card">
                        <h4>GAD-7</h4>
                        <p>Anxiety screening questionnaire (7 questions, ~2 minutes)</p>
                        <button class="btn btn-outline start-assessment-btn" data-assessment="GAD7">
                            Start GAD-7
                        </button>
                    </div>
                    
                    <div class="assessment-card">
                        <h4>DSM-5 Level 1</h4>
                        <p>Comprehensive mental health screening (23 questions, ~5 minutes)</p>
                        <button class="btn btn-outline start-assessment-btn" data-assessment="DSM5Level1">
                            Start DSM-5 Screening
                        </button>
                    </div>
                </div>
                
                <div class="assessment-disclaimer">
                    <p><em>These assessments are completely optional and confidential. Your responses will only be used to help match you with appropriate mental health providers.</em></p>
                </div>
            </div>
        `;

        return assessmentHtml;
    }
}

// Initialize assessment manager
const assessmentManager = new AssessmentManager();

// Export for use in other scripts
window.assessmentManager = assessmentManager;

