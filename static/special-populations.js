/**
 * Special Populations Support System
 * Handles resource display, filtering, and quick access for underserved communities
 */

class SpecialPopulationsSystem {
    constructor() {
        this.populationData = {};
        this.universityResources = [];
        this.initializeEventListeners();
        this.loadPopulationData();
        this.loadUniversityResources();
    }

    initializeEventListeners() {
        // Modal close events
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('modal-close') || e.target.classList.contains('modal')) {
                this.closeModal();
            }
        });

        // Crisis detection
        document.addEventListener('keyup', (e) => {
            this.detectCrisisKeywords(e.target.value);
        });
    }

    async loadPopulationData() {
        try {
            const response = await fetch('/api/special-populations');
            const populations = await response.json();
            
            this.populationData = populations.reduce((acc, pop) => {
                acc[pop.id] = pop;
                return acc;
            }, {});
        } catch (error) {
            console.error('Error loading population data:', error);
            this.showError('Failed to load population resources');
        }
    }

    async loadUniversityResources() {
        try {
            const response = await fetch('/api/university-resources');
            this.universityResources = await response.json();
        } catch (error) {
            console.error('Error loading university resources:', error);
        }
    }

    showPopulationDetails(populationType) {
        const population = this.populationData[populationType];
        if (!population) {
            this.showError('Population data not found');
            return;
        }

        const modal = document.getElementById('population-modal');
        const title = document.getElementById('modal-title');
        const body = document.getElementById('modal-body');

        title.textContent = population.name;
        body.innerHTML = `
            <div class="population-description">
                <p>${population.description}</p>
            </div>

            <div class="population-resources">
                <h3>Resources & Services</h3>
                <div class="resource-list">
                    ${population.resources.map(resource => `
                        <div class="resource-item">
                            <h4>${resource.name}</h4>
                            ${resource.description ? `<p>${resource.description}</p>` : ''}
                            <div class="resource-contact">
                                <a href="${resource.url}" target="_blank" class="btn btn-primary">Visit Website</a>
                            </div>
                        </div>
                    `).join('')}
                </div>
            </div>

            ${population.eligibility_criteria ? `
                <div class="eligibility-section">
                    <h3>Eligibility</h3>
                    <p>${population.eligibility_criteria}</p>
                </div>
            ` : ''}

            ${population.contact_info ? `
                <div class="contact-section">
                    <h3>Contact Information</h3>
                    <p>${population.contact_info}</p>
                </div>
            ` : ''}

            <div class="population-actions">
                <button class="btn btn-primary" onclick="specialPopulationsSystem.findProviders('${populationType}')">
                    Find Mental Health Providers
                </button>
                <button class="btn btn-outline" onclick="specialPopulationsSystem.startAssessment('${populationType}')">
                    Take Assessment
                </button>
            </div>
        `;

        modal.style.display = 'block';
    }

    showHousingResources() {
        const modal = document.getElementById('housing-modal');
        modal.style.display = 'block';
    }

    showUniversityResources() {
        const modal = document.getElementById('university-modal');
        const content = document.getElementById('university-resources-content');
        
        content.innerHTML = `
            <div class="university-resources-grid">
                ${this.universityResources.map(resource => `
                    <div class="university-resource-card">
                        <h3>${resource.university_name}</h3>
                        <h4>${resource.resource_name}</h4>
                        <p>${resource.description}</p>
                        
                        <div class="target-populations">
                            <h5>Target Populations:</h5>
                            <div class="population-tags">
                                ${resource.target_populations.map(pop => `
                                    <span class="population-tag">${pop}</span>
                                `).join('')}
                            </div>
                        </div>

                        <div class="services-offered">
                            <h5>Services Offered:</h5>
                            <div class="service-tags">
                                ${resource.services_offered.map(service => `
                                    <span class="service-tag">${service}</span>
                                `).join('')}
                            </div>
                        </div>

                        <div class="resource-contact">
                            <div class="contact-info">
                                <span class="phone">${resource.contact_info}</span>
                            </div>
                            <a href="${resource.website}" target="_blank" class="btn btn-primary">Visit Website</a>
                        </div>
                    </div>
                `).join('')}
            </div>
        `;

        modal.style.display = 'block';
    }

    showMedicationResources() {
        const modal = document.getElementById('medication-modal');
        modal.style.display = 'block';
    }

    closeModal() {
        const modals = document.querySelectorAll('.modal');
        modals.forEach(modal => {
            modal.style.display = 'none';
        });
    }

    async findProviders(populationType) {
        try {
            // Start referral session with population context
            const referralResponse = await fetch('/api/referral/start', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    conversation_id: 'special_population_' + populationType + '_' + Date.now(),
                    user_id: null,
                    context: {
                        special_population: populationType,
                        needs_assessment: true
                    }
                })
            });

            const referralData = await referralResponse.json();
            
            // Redirect to directory with population filter
            window.location.href = `/directory?population=${populationType}&session_id=${referralData.session_id}`;
        } catch (error) {
            console.error('Error finding providers:', error);
            this.showError('Failed to find providers');
        }
    }

    startAssessment(populationType) {
        // Redirect to assessment with population context
        window.location.href = `/assessment?population=${populationType}`;
    }

    detectCrisisKeywords(text) {
        const crisisKeywords = [
            'suicide', 'kill myself', 'end my life', 'not worth living',
            'self harm', 'hurt myself', 'want to die', 'better off dead'
        ];
        
        const hasCrisisKeywords = crisisKeywords.some(keyword => 
            text.toLowerCase().includes(keyword)
        );

        const crisisBanner = document.getElementById('crisis-banner');
        if (hasCrisisKeywords) {
            crisisBanner.style.display = 'block';
        } else {
            crisisBanner.style.display = 'none';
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

// Global functions for template onclick handlers
function showPopulationDetails(populationType) {
    window.specialPopulationsSystem.showPopulationDetails(populationType);
}

function showHousingResources() {
    window.specialPopulationsSystem.showHousingResources();
}

function showUniversityResources() {
    window.specialPopulationsSystem.showUniversityResources();
}

function showMedicationResources() {
    window.specialPopulationsSystem.showMedicationResources();
}

function closeModal() {
    window.specialPopulationsSystem.closeModal();
}

// Initialize the system when the page loads
document.addEventListener('DOMContentLoaded', () => {
    window.specialPopulationsSystem = new SpecialPopulationsSystem();
});
