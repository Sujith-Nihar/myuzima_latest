/**
 * The Loop - Automated Referral System
 * Manages the complete referral workflow from assessment to provider connection
 */

class LoopIntegrationSystem {
    constructor() {
        this.currentSession = null;
        this.sessionHistory = [];
        this.matchedProviders = [];
        this.currentStep = 0;
        this.isActive = false;
        
        this.initializeEventListeners();
        this.loadSessionHistory();
        this.checkForActiveSession();
    }

    initializeEventListeners() {
        // Step completion events
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('complete-step')) {
                const stepId = e.target.dataset.stepId;
                this.completeStep(stepId);
            }
        });

        // Provider selection events
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('select-provider')) {
                const providerId = e.target.dataset.providerId;
                this.selectProvider(providerId);
            }
        });
    }

    async checkForActiveSession() {
        try {
            // Check if there's an active session in localStorage
            const activeSessionId = localStorage.getItem('activeLoopSession');
            if (activeSessionId) {
                await this.loadSession(activeSessionId);
            }
        } catch (error) {
            console.error('Error checking for active session:', error);
        }
    }

    async loadSessionHistory() {
        try {
            // In a real implementation, this would fetch from the API
            const history = JSON.parse(localStorage.getItem('loopSessionHistory') || '[]');
            this.sessionHistory = history;
        } catch (error) {
            console.error('Error loading session history:', error);
        }
    }

    async startNewSession() {
        try {
            const response = await fetch('/api/referral/start', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    conversation_id: 'loop_session_' + Date.now(),
                    user_id: null,
                    context: {
                        source: 'loop_integration',
                        preferences: this.getUserPreferences()
                    }
                })
            });

            const data = await response.json();
            this.currentSession = {
                id: data.session_id,
                status: 'started',
                steps: [],
                created_at: new Date().toISOString(),
                current_step_index: 0
            };

            localStorage.setItem('activeLoopSession', this.currentSession.id);
            this.updateDashboard();
            this.showSuccess('New referral session started!');
        } catch (error) {
            console.error('Error starting new session:', error);
            this.showError('Failed to start new session');
        }
    }

    async loadSession(sessionId) {
        try {
            const response = await fetch(`/api/referral/${sessionId}/status`);
            const session = await response.json();
            
            this.currentSession = session;
            this.currentStep = session.current_step_index || 0;
            this.isActive = true;
            
            this.updateDashboard();
            this.loadMatchedProviders();
        } catch (error) {
            console.error('Error loading session:', error);
            this.showError('Failed to load session');
        }
    }

    async startAssessment() {
        if (!this.currentSession) {
            await this.startNewSession();
        }
        
        // Redirect to assessment with session context
        window.location.href = `/assessment?session_id=${this.currentSession.id}&source=loop`;
    }

    async skipToProviderSearch() {
        if (!this.currentSession) {
            await this.startNewSession();
        }
        
        // Skip assessment and go directly to provider search
        await this.completeStep('assessment_skipped');
        window.location.href = `/directory?session_id=${this.currentSession.id}&source=loop`;
    }

    async completeStep(stepId) {
        if (!this.currentSession) {
            this.showError('No active session');
            return;
        }

        try {
            const response = await fetch(`/api/referral/${this.currentSession.id}/complete-step`, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    step_id: stepId,
                    result_data: {
                        completed_at: new Date().toISOString(),
                        user_action: 'manual_completion'
                    }
                })
            });

            if (response.ok) {
                await this.loadSession(this.currentSession.id);
                this.showSuccess('Step completed successfully!');
            } else {
                this.showError('Failed to complete step');
            }
        } catch (error) {
            console.error('Error completing step:', error);
            this.showError('Failed to complete step');
        }
    }

    async selectProvider(providerId) {
        if (!this.currentSession) {
            this.showError('No active session');
            return;
        }

        try {
            // Add provider selection to session
            await this.completeStep('provider_selected');
            
            // Redirect to provider details or contact page
            window.location.href = `/directory?provider=${providerId}&session_id=${this.currentSession.id}`;
        } catch (error) {
            console.error('Error selecting provider:', error);
            this.showError('Failed to select provider');
        }
    }

    async loadMatchedProviders() {
        if (!this.currentSession) {
            return;
        }

        try {
            // In a real implementation, this would fetch from the API based on session data
            const mockProviders = [
                {
                    id: 'provider_1',
                    name: 'Dr. Sarah Johnson',
                    specialty: 'Depression & Anxiety',
                    rating: 4.8,
                    distance: '2.3 miles',
                    insurance: ['Blue Cross', 'Aetna'],
                    tags: ['LGBTQ+ Friendly', 'Student Discount']
                },
                {
                    id: 'provider_2',
                    name: 'Dr. Michael Chen',
                    specialty: 'Trauma & PTSD',
                    rating: 4.9,
                    distance: '1.7 miles',
                    insurance: ['Blue Cross', 'Medicaid'],
                    tags: ['Veteran Specialist', 'Sliding Scale']
                }
            ];

            this.matchedProviders = mockProviders;
            this.displayMatchedProviders();
        } catch (error) {
            console.error('Error loading matched providers:', error);
        }
    }

    displayMatchedProviders() {
        const container = document.getElementById('matched-providers');
        const count = document.getElementById('provider-count');
        const grid = document.getElementById('providers-grid');

        if (this.matchedProviders.length > 0) {
            container.style.display = 'block';
            count.textContent = `${this.matchedProviders.length} providers found`;
            
            grid.innerHTML = this.matchedProviders.map(provider => `
                <div class="provider-card">
                    <div class="provider-header">
                        <h3>${provider.name}</h3>
                        <div class="provider-rating">
                            <span class="stars">${'★'.repeat(Math.floor(provider.rating))}</span>
                            <span class="rating-number">${provider.rating}</span>
                        </div>
                    </div>
                    <div class="provider-details">
                        <p class="specialty">${provider.specialty}</p>
                        <p class="distance">📍 ${provider.distance}</p>
                        <div class="insurance">
                            <strong>Insurance:</strong> ${provider.insurance.join(', ')}
                        </div>
                        <div class="tags">
                            ${provider.tags.map(tag => `<span class="tag">${tag}</span>`).join('')}
                        </div>
                    </div>
                    <div class="provider-actions">
                        <button class="btn btn-primary select-provider" data-provider-id="${provider.id}">
                            Select Provider
                        </button>
                        <button class="btn btn-outline" onclick="window.open('/directory?provider=${provider.id}', '_blank')">
                            View Details
                        </button>
                    </div>
                </div>
            `).join('');
        } else {
            container.style.display = 'none';
        }
    }

    updateDashboard() {
        if (!this.currentSession) {
            this.showInitialState();
            return;
        }

        // Update session info
        document.getElementById('current-session-id').textContent = this.currentSession.id;
        document.getElementById('session-status').textContent = this.currentSession.status;

        // Update step statuses
        this.updateStepStatuses();
        
        // Update current action
        this.updateCurrentAction();
    }

    updateStepStatuses() {
        const steps = this.currentSession.steps || [];
        
        for (let i = 1; i <= 4; i++) {
            const stepElement = document.getElementById(`step-${i}`);
            const statusElement = document.getElementById(`step-${i}-status`);
            
            if (i <= this.currentStep) {
                stepElement.classList.add('completed');
                statusElement.textContent = 'Completed';
            } else if (i === this.currentStep + 1) {
                stepElement.classList.add('active');
                statusElement.textContent = 'In Progress';
            } else {
                stepElement.classList.remove('completed', 'active');
                statusElement.textContent = 'Pending';
            }
        }
    }

    updateCurrentAction() {
        const actionContent = document.getElementById('action-content');
        const actionUrgency = document.getElementById('action-urgency');
        
        if (this.currentStep === 0) {
            actionContent.innerHTML = `
                <p>Start your mental health journey by taking an assessment to understand your needs and find the right support.</p>
                <div class="action-buttons">
                    <button class="btn btn-primary" onclick="loopSystem.startAssessment()">
                        Start Assessment
                    </button>
                    <button class="btn btn-outline" onclick="loopSystem.skipToProviderSearch()">
                        Skip to Provider Search
                    </button>
                </div>
            `;
            actionUrgency.textContent = 'Normal';
        } else if (this.currentStep === 1) {
            actionContent.innerHTML = `
                <p>Great! Assessment completed. We're now finding providers that match your specific needs and preferences.</p>
                <div class="action-buttons">
                    <button class="btn btn-primary" onclick="loopSystem.viewMatchedProviders()">
                        View Matched Providers
                    </button>
                </div>
            `;
            actionUrgency.textContent = 'Priority';
        } else if (this.currentStep === 2) {
            actionContent.innerHTML = `
                <p>Providers have been matched! Contact them to schedule your first appointment.</p>
                <div class="action-buttons">
                    <button class="btn btn-primary" onclick="loopSystem.contactProviders()">
                        Contact Providers
                    </button>
                </div>
            `;
            actionUrgency.textContent = 'Priority';
        } else {
            actionContent.innerHTML = `
                <p>Your referral process is complete! We'll follow up to ensure you're getting the care you need.</p>
                <div class="action-buttons">
                    <button class="btn btn-primary" onclick="loopSystem.scheduleFollowUp()">
                        Schedule Follow-up
                    </button>
                </div>
            `;
            actionUrgency.textContent = 'Normal';
        }
    }

    showInitialState() {
        document.getElementById('current-session-id').textContent = 'Not Started';
        document.getElementById('session-status').textContent = 'Ready to Begin';
        
        // Reset all steps
        for (let i = 1; i <= 4; i++) {
            const stepElement = document.getElementById(`step-${i}`);
            const statusElement = document.getElementById(`step-${i}-status`);
            stepElement.classList.remove('completed', 'active');
            statusElement.textContent = 'Pending';
        }
    }

    viewMatchedProviders() {
        const providersSection = document.getElementById('matched-providers');
        providersSection.scrollIntoView({ behavior: 'smooth' });
    }

    contactProviders() {
        // Redirect to directory with session context
        window.location.href = `/directory?session_id=${this.currentSession.id}&action=contact`;
    }

    scheduleFollowUp() {
        this.showSuccess('Follow-up scheduled! We\'ll check in with you in 2 weeks.');
    }

    viewSessionHistory() {
        const modal = document.getElementById('session-history-modal');
        const historyList = document.getElementById('history-list');
        
        historyList.innerHTML = this.sessionHistory.map(session => `
            <div class="history-item">
                <div class="history-header">
                    <h4>Session ${session.id}</h4>
                    <span class="history-date">${new Date(session.created_at).toLocaleDateString()}</span>
                </div>
                <div class="history-status">Status: ${session.status}</div>
                <div class="history-steps">Steps completed: ${session.current_step_index || 0}/4</div>
            </div>
        `).join('');
        
        modal.style.display = 'block';
    }

    getHelp() {
        const modal = document.getElementById('help-modal');
        modal.style.display = 'block';
    }

    contactSupport() {
        // In a real implementation, this would open a chat or contact form
        this.showSuccess('Support team will contact you within 24 hours.');
    }

    closeModal() {
        const modals = document.querySelectorAll('.modal');
        modals.forEach(modal => {
            modal.style.display = 'none';
        });
    }

    hideSteps() {
        document.getElementById('loop-steps').style.display = 'none';
    }

    getUserPreferences() {
        // In a real implementation, this would gather user preferences
        return {
            location: 'Chicago, IL',
            insurance: 'Blue Cross',
            preferences: ['LGBTQ+ Friendly', 'Student Discount']
        };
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

// Global functions for template onclick handlers
function startAssessment() {
    window.loopSystem.startAssessment();
}

function skipToProviderSearch() {
    window.loopSystem.skipToProviderSearch();
}

function viewMatchedProviders() {
    window.loopSystem.viewMatchedProviders();
}

function contactProviders() {
    window.loopSystem.contactProviders();
}

function scheduleFollowUp() {
    window.loopSystem.scheduleFollowUp();
}

function viewSessionHistory() {
    window.loopSystem.viewSessionHistory();
}

function getHelp() {
    window.loopSystem.getHelp();
}

function contactSupport() {
    window.loopSystem.contactSupport();
}

function closeModal() {
    window.loopSystem.closeModal();
}

function hideSteps() {
    window.loopSystem.hideSteps();
}

// Initialize the system when the page loads
document.addEventListener('DOMContentLoaded', () => {
    window.loopSystem = new LoopIntegrationSystem();
});
