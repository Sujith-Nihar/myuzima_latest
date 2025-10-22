// Black Doctors Directory JavaScript
class BlackDoctorsDirectory {
    constructor() {
        this.providers = [];
        this.filteredProviders = [];
        this.userLocation = null;
        this.isInHealthDesert = false;
        
        this.initializeEventListeners();
        this.loadProviders();
    }

    initializeEventListeners() {
        // Location check
        const checkLocationBtn = document.getElementById('check-location');
        if (checkLocationBtn) {
            checkLocationBtn.addEventListener('click', () => this.checkUserLocation());
        }

        // Filter changes
        const filters = [
            'specialty-filter', 'insurance-filter', 'language-filter', 
            'age-group-filter', 'telehealth-filter', 'sliding-scale-filter',
            'crisis-services-filter', 'lgbtq-affirming-filter', 'sort-by'
        ];

        filters.forEach(filterId => {
            const filter = document.getElementById(filterId);
            if (filter) {
                filter.addEventListener('change', () => this.applyFilters());
            }
        });

        // Dismiss health desert alert
        const dismissBtn = document.getElementById('dismiss-desert-alert');
        if (dismissBtn) {
            dismissBtn.addEventListener('click', () => {
                document.getElementById('health-desert-alert').style.display = 'none';
            });
        }
    }

    async loadProviders() {
        try {
            // First try to load from the comprehensive Black doctors directory
            const blackDoctorsResponse = await fetch('/api/black-doctors');
            if (blackDoctorsResponse.ok) {
                this.providers = await blackDoctorsResponse.json();
                console.log(`✅ Loaded ${this.providers.length} Black healthcare providers from directory`);
            } else {
                // Fallback to filtering from general providers
                const response = await fetch('/api/providers');
                const allProviders = await response.json();
                
                // Filter for Black providers
                this.providers = allProviders.filter(provider => {
                    return provider.race && 
                           (provider.race.toLowerCase().includes('black') || 
                            provider.race.toLowerCase().includes('african american'));
                });
                console.log(`✅ Loaded ${this.providers.length} Black healthcare providers from general directory`);
            }

            this.filteredProviders = [...this.providers];
            this.displayProviders();
            this.updateResultsCount();
            
            // Load additional resources
            this.loadEducationalResources();
            this.loadProfessionalOrganizations();
            
        } catch (error) {
            console.error('Error loading providers:', error);
            this.showError('Failed to load providers. Please try again.');
        }
    }

    async checkUserLocation() {
        const zipcodeInput = document.getElementById('user-zipcode');
        const zipcode = zipcodeInput.value.trim();
        
        if (!zipcode || !/^\d{5}$/.test(zipcode)) {
            alert('Please enter a valid 5-digit zip code');
            return;
        }

        try {
            const response = await fetch('/api/health-desert/check', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    zip_code: zipcode,
                    city: 'Chicago', // Default to Chicago for now
                    state: 'IL'
                })
            });

            const result = await response.json();
            
            if (result.is_in_desert) {
                this.isInHealthDesert = true;
                this.showHealthDesertAlert(result.desert_info);
            } else {
                this.isInHealthDesert = false;
                this.hideHealthDesertAlert();
            }

            // Update distance calculations for providers
            this.updateProviderDistances(zipcode);
            this.applyFilters();
            
        } catch (error) {
            console.error('Error checking location:', error);
            alert('Unable to check location. Please try again.');
        }
    }

    showHealthDesertAlert(desertInfo) {
        const alert = document.getElementById('health-desert-alert');
        const message = document.getElementById('desert-message');
        
        if (desertInfo) {
            message.textContent = `You are located in a Health Professional Shortage Area (HPSA). ${desertInfo.name} has been designated as a mental health shortage area. We'll prioritize providers with telehealth options and crisis services for you.`;
        } else {
            message.textContent = 'You are located in a Health Professional Shortage Area. We\'ll help you find the best available resources.';
        }
        
        alert.style.display = 'block';
        alert.scrollIntoView({ behavior: 'smooth' });
    }

    hideHealthDesertAlert() {
        document.getElementById('health-desert-alert').style.display = 'none';
    }

    updateProviderDistances(zipcode) {
        // In a real implementation, this would calculate actual distances
        // For now, we'll simulate distance based on zip code patterns
        this.providers.forEach(provider => {
            const providerZip = provider.zip;
            const distance = this.calculateDistance(zipcode, providerZip);
            provider.distance_miles = distance;
        });
    }

    calculateDistance(userZip, providerZip) {
        // Simple distance calculation based on zip code patterns
        // In production, would use actual geographic coordinates
        const userNum = parseInt(userZip);
        const providerNum = parseInt(providerZip);
        const diff = Math.abs(userNum - providerNum);
        
        // Rough approximation: 1 mile per 100 zip code difference
        return Math.max(0.1, diff / 100.0);
    }

    applyFilters() {
        const specialtyFilter = document.getElementById('specialty-filter')?.value || '';
        const insuranceFilter = document.getElementById('insurance-filter')?.value || '';
        const languageFilter = document.getElementById('language-filter')?.value || '';
        const ageGroupFilter = document.getElementById('age-group-filter')?.value || '';
        const telehealthFilter = document.getElementById('telehealth-filter')?.checked || false;
        const slidingScaleFilter = document.getElementById('sliding-scale-filter')?.checked || false;
        const crisisServicesFilter = document.getElementById('crisis-services-filter')?.checked || false;
        const lgbtqAffirmingFilter = document.getElementById('lgbtq-affirming-filter')?.checked || false;

        this.filteredProviders = this.providers.filter(provider => {
            // Specialty filter
            if (specialtyFilter && !provider.specialty.some(s => s.toLowerCase().includes(specialtyFilter.toLowerCase()))) {
                return false;
            }

            // Insurance filter
            if (insuranceFilter && !provider.insurance_accepted.some(i => i.toLowerCase().includes(insuranceFilter.toLowerCase()))) {
                return false;
            }

            // Language filter
            if (languageFilter && !provider.languages.some(l => l.toLowerCase().includes(languageFilter.toLowerCase()))) {
                return false;
            }

            // Age group filter
            if (ageGroupFilter && !provider.age_groups.some(a => a.toLowerCase().includes(ageGroupFilter.toLowerCase()))) {
                return false;
            }

            // Service filters
            if (telehealthFilter && !provider.telehealth_available) {
                return false;
            }

            if (slidingScaleFilter && !provider.sliding_scale) {
                return false;
            }

            if (crisisServicesFilter && !provider.crisis_services) {
                return false;
            }

            if (lgbtqAffirmingFilter && !provider.cultural_specialties.some(c => c.toLowerCase().includes('lgbtq'))) {
                return false;
            }

            return true;
        });

        // Sort results
        this.sortProviders();
        this.displayProviders();
        this.updateResultsCount();
    }

    sortProviders() {
        const sortBy = document.getElementById('sort-by')?.value || 'distance';

        this.filteredProviders.sort((a, b) => {
            switch (sortBy) {
                case 'distance':
                    const aDist = a.distance_miles || 999;
                    const bDist = b.distance_miles || 999;
                    return aDist - bDist;
                
                case 'rating':
                    // Would use actual ratings in production
                    return Math.random() - 0.5; // Random for now
                
                case 'name':
                    return a.clinic_name.localeCompare(b.clinic_name);
                
                case 'specialty':
                    return a.specialty[0]?.localeCompare(b.specialty[0] || '') || 0;
                
                case 'availability':
                    // Prioritize providers with more availability info
                    const aAvail = a.availability_hours ? 1 : 0;
                    const bAvail = b.availability_hours ? 1 : 0;
                    return bAvail - aAvail;
                
                default:
                    return 0;
            }
        });
    }

    displayProviders() {
        const grid = document.getElementById('providers-grid');
        const noResults = document.getElementById('no-results');
        
        if (!grid) return;

        if (this.filteredProviders.length === 0) {
            grid.innerHTML = '';
            noResults.style.display = 'block';
            return;
        }

        noResults.style.display = 'none';
        grid.innerHTML = '';

        this.filteredProviders.forEach(provider => {
            const card = this.createProviderCard(provider);
            grid.appendChild(card);
        });
    }

    createProviderCard(provider) {
        const card = document.createElement('div');
        card.className = 'provider-card black-doctor-card';

        // Calculate rating (mock data for now)
        const rating = this.calculateMockRating(provider);
        const ratingStars = '★'.repeat(rating) + '☆'.repeat(5 - rating);

        // Distance display
        const distanceText = provider.distance_miles ? 
            `📍 ${this.formatDistance(provider.distance_miles)} away` : 
            '📍 Distance unknown';

        // Features
        const features = [];
        if (provider.telehealth_available) features.push('💻 Telehealth');
        if (provider.sliding_scale) features.push('💰 Sliding Scale');
        if (provider.crisis_services) features.push('🆘 Crisis Services');
        if (provider.cultural_specialties.some(c => c.toLowerCase().includes('lgbtq'))) {
            features.push('🏳️‍🌈 LGBTQ+ Affirming');
        }

        card.innerHTML = `
            <div class="provider-header">
                <h3 class="provider-name">${provider.clinic_name}</h3>
                <div class="provider-rating">
                    <span class="stars">${ratingStars}</span>
                    <span class="rating-text">${rating}/5</span>
                </div>
            </div>

            ${provider.first_name && provider.last_name ? 
                `<p class="provider-doctor">${provider.first_name} ${provider.last_name}</p>` : ''}

            <div class="provider-details">
                <div class="provider-detail">
                    <span class="detail-icon">📍</span>
                    <span>${provider.street_address}</span>
                </div>
                <div class="provider-detail">
                    <span class="detail-icon">📏</span>
                    <span>${distanceText}</span>
                </div>
                ${provider.phone ? `
                <div class="provider-detail">
                    <span class="detail-icon">📞</span>
                    <span><a href="tel:${provider.phone}">${provider.phone}</a></span>
                </div>` : ''}
                ${provider.website ? `
                <div class="provider-detail">
                    <span class="detail-icon">🌐</span>
                    <span><a href="${provider.website}" target="_blank" rel="noopener">Visit Website</a></span>
                </div>` : ''}
            </div>

            ${provider.specialty.length > 0 ? `
            <div class="provider-specialties">
                <span class="detail-icon">🎯</span>
                <span>${provider.specialty.join(', ')}</span>
            </div>` : ''}

            ${provider.languages.length > 1 ? `
            <div class="provider-languages">
                <span class="detail-icon">🌍</span>
                <span>${provider.languages.join(', ')}</span>
            </div>` : ''}

            ${features.length > 0 ? `
            <div class="provider-features">
                ${features.map(feature => `<span class="feature-tag">${feature}</span>`).join('')}
            </div>` : ''}

            ${provider.availability_hours ? `
            <div class="provider-hours">
                <span class="detail-icon">🕒</span>
                <span>${provider.availability_hours}</span>
            </div>` : ''}

            <div class="provider-actions">
                ${provider.phone ? `
                <a href="tel:${provider.phone}" class="btn btn-primary btn-small">
                    📞 Call Now
                </a>` : ''}
                ${provider.website ? `
                <a href="${provider.website}" target="_blank" rel="noopener" class="btn btn-secondary btn-small">
                    🌐 Visit Website
                </a>` : ''}
                <button onclick="window.blackDoctorsDirectory.copyProviderInfo('${provider.clinic_name.replace(/'/g, "\\'")}', '${provider.phone || ''}', '${provider.street_address.replace(/'/g, "\\'")}', '${provider.website || ''}');" class="btn btn-outline btn-small">
                    📋 Copy Info
                </button>
            </div>
        `;

        return card;
    }

    calculateMockRating(provider) {
        // Mock rating calculation based on provider features
        let rating = 3; // Base rating
        
        if (provider.telehealth_available) rating += 0.5;
        if (provider.sliding_scale) rating += 0.5;
        if (provider.crisis_services) rating += 0.5;
        if (provider.phone) rating += 0.5;
        if (provider.website) rating += 0.3;
        if (provider.languages.length > 1) rating += 0.2;
        
        return Math.min(5, Math.round(rating));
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

    updateResultsCount() {
        const countElement = document.getElementById('results-count');
        if (countElement) {
            countElement.textContent = `${this.filteredProviders.length} Black healthcare provider${this.filteredProviders.length !== 1 ? 's' : ''} found`;
        }
    }

    copyProviderInfo(clinicName, phone, address, website) {
        let contactInfo = `${clinicName}\n📍 ${address}`;
        if (phone && phone.trim()) {
            contactInfo += `\n📞 ${phone}`;
        }
        if (website && website.trim()) {
            contactInfo += `\n🌐 ${website}`;
        }
        
        if (navigator.clipboard && navigator.clipboard.writeText) {
            navigator.clipboard.writeText(contactInfo).then(() => {
                this.showToast('Provider information copied to clipboard! 📋');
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
            this.showToast('Provider information copied! 📋');
        } catch (err) {
            this.showToast('Unable to copy. Please manually copy the information.');
        }
        
        document.body.removeChild(textArea);
    }

    showToast(message) {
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

    async loadEducationalResources() {
        try {
            const response = await fetch('/api/black-doctors/educational-resources');
            if (response.ok) {
                const resources = await response.json();
                this.displayEducationalResources(resources);
            }
        } catch (error) {
            console.error('Error loading educational resources:', error);
        }
    }

    async loadProfessionalOrganizations() {
        try {
            const response = await fetch('/api/black-doctors/organizations');
            if (response.ok) {
                const organizations = await response.json();
                this.displayProfessionalOrganizations(organizations);
            }
        } catch (error) {
            console.error('Error loading professional organizations:', error);
        }
    }

    displayEducationalResources(resources) {
        const container = document.getElementById('health-disparities-resources');
        if (!container || !resources) return;

        container.innerHTML = resources.map(resource => `
            <div class="resource-item">
                <h4>${resource.title}</h4>
                <p>${resource.description}</p>
                <div class="resource-topics">
                    ${resource.topics.map(topic => `<span class="topic-tag">${topic}</span>`).join('')}
                </div>
                <a href="${resource.url}" target="_blank" rel="noopener" class="btn btn-outline btn-small">
                    📖 Read More
                </a>
            </div>
        `).join('');
    }

    displayProfessionalOrganizations(organizations) {
        const container = document.getElementById('professional-organizations');
        if (!container || !organizations) return;

        container.innerHTML = organizations.map(org => `
            <div class="organization-item">
                <h4>${org.name}</h4>
                <p>${org.description}</p>
                <div class="organization-services">
                    ${org.services.map(service => `<span class="service-tag">${service}</span>`).join('')}
                </div>
                <div class="organization-contact">
                    <p><strong>Established:</strong> ${org.established}</p>
                    <p><strong>Address:</strong> ${org.address}</p>
                    ${org.phone ? `<p><strong>Phone:</strong> <a href="tel:${org.phone}">${org.phone}</a></p>` : ''}
                    ${org.website ? `<p><strong>Website:</strong> <a href="${org.website}" target="_blank" rel="noopener">Visit Website</a></p>` : ''}
                </div>
            </div>
        `).join('');
    }

    showError(message) {
        const grid = document.getElementById('providers-grid');
        if (grid) {
            grid.innerHTML = `
                <div class="error-message">
                    <h3>❌ Error</h3>
                    <p>${message}</p>
                    <button class="btn btn-primary" onclick="window.blackDoctorsDirectory.loadProviders()">Try Again</button>
                </div>
            `;
        }
    }
}

// Global functions for template interactions
function filterBySpecialty(specialty) {
    const specialtyFilter = document.getElementById('specialty-filter');
    if (specialtyFilter) {
        specialtyFilter.value = specialty;
        window.blackDoctorsDirectory.applyFilters();
    }
}

function showLGBTQResources() {
    hideAllSpecializedSections();
    const section = document.getElementById('lgbtq-resources');
    if (section) {
        section.style.display = 'block';
        section.scrollIntoView({ behavior: 'smooth' });
        loadLGBTQProviders();
    }
}

function showVeteransResources() {
    hideAllSpecializedSections();
    const section = document.getElementById('veterans-resources');
    if (section) {
        section.style.display = 'block';
        section.scrollIntoView({ behavior: 'smooth' });
        loadVeteransProviders();
    }
}

function showUniversityResources() {
    hideAllSpecializedSections();
    const section = document.getElementById('university-resources');
    if (section) {
        section.style.display = 'block';
        section.scrollIntoView({ behavior: 'smooth' });
        loadUniversityResources();
    }
}

function showCrisisSupport() {
    hideAllSpecializedSections();
    const section = document.getElementById('crisis-support');
    if (section) {
        section.style.display = 'block';
        section.scrollIntoView({ behavior: 'smooth' });
        loadCrisisProviders();
    }
}

function hideAllSpecializedSections() {
    const sections = [
        'lgbtq-resources',
        'veterans-resources', 
        'university-resources',
        'crisis-support'
    ];
    
    sections.forEach(sectionId => {
        const section = document.getElementById(sectionId);
        if (section) {
            section.style.display = 'none';
        }
    });
}

async function loadLGBTQProviders() {
    try {
        const lgbtqProviders = window.blackDoctorsDirectory.providers.filter(provider => 
            provider.cultural_specialties && 
            provider.cultural_specialties.some(specialty => 
                specialty.toLowerCase().includes('lgbtq')
            )
        );
        
        const container = document.getElementById('lgbtq-providers-list');
        if (container) {
            if (lgbtqProviders.length > 0) {
                container.innerHTML = lgbtqProviders.map(provider => `
                    <div class="provider-mini-card">
                        <h4>${provider.clinic_name}</h4>
                        ${provider.first_name && provider.last_name ? `<p><strong>${provider.first_name} ${provider.last_name}</strong></p>` : ''}
                        <p>${provider.specialty.join(', ')}</p>
                        ${provider.phone ? `<p><a href="tel:${provider.phone}">📞 ${provider.phone}</a></p>` : ''}
                        ${provider.website ? `<p><a href="${provider.website}" target="_blank">🌐 Website</a></p>` : ''}
                    </div>
                `).join('');
            } else {
                container.innerHTML = '<p>No LGBTQ+ affirming providers found. Try adjusting your search criteria.</p>';
            }
        }
    } catch (error) {
        console.error('Error loading LGBTQ+ providers:', error);
    }
}

async function loadVeteransProviders() {
    try {
        const veteransProviders = window.blackDoctorsDirectory.providers.filter(provider => 
            provider.cultural_specialties && 
            provider.cultural_specialties.some(specialty => 
                specialty.toLowerCase().includes('veterans') || 
                specialty.toLowerCase().includes('military')
            )
        );
        
        const container = document.getElementById('veterans-providers-list');
        if (container) {
            if (veteransProviders.length > 0) {
                container.innerHTML = veteransProviders.map(provider => `
                    <div class="provider-mini-card">
                        <h4>${provider.clinic_name}</h4>
                        ${provider.first_name && provider.last_name ? `<p><strong>${provider.first_name} ${provider.last_name}</strong></p>` : ''}
                        <p>${provider.specialty.join(', ')}</p>
                        ${provider.phone ? `<p><a href="tel:${provider.phone}">📞 ${provider.phone}</a></p>` : ''}
                        ${provider.website ? `<p><a href="${provider.website}" target="_blank">🌐 Website</a></p>` : ''}
                    </div>
                `).join('');
            } else {
                container.innerHTML = '<p>No veterans mental health providers found. Try adjusting your search criteria.</p>';
            }
        }
    } catch (error) {
        console.error('Error loading veterans providers:', error);
    }
}

async function loadCrisisProviders() {
    try {
        const crisisProviders = window.blackDoctorsDirectory.providers.filter(provider => 
            provider.crisis_services === true
        );
        
        const container = document.getElementById('crisis-providers-list');
        if (container) {
            if (crisisProviders.length > 0) {
                container.innerHTML = crisisProviders.map(provider => `
                    <div class="provider-mini-card crisis-provider">
                        <h4>${provider.clinic_name}</h4>
                        ${provider.first_name && provider.last_name ? `<p><strong>${provider.first_name} ${provider.last_name}</strong></p>` : ''}
                        <p>${provider.specialty.join(', ')}</p>
                        ${provider.phone ? `<p><a href="tel:${provider.phone}" class="crisis-phone">📞 ${provider.phone}</a></p>` : ''}
                        ${provider.website ? `<p><a href="${provider.website}" target="_blank">🌐 Website</a></p>` : ''}
                        <p class="crisis-note">🆘 Available for crisis intervention</p>
                    </div>
                `).join('');
            } else {
                container.innerHTML = '<p>No crisis intervention providers found. Use the crisis hotlines above for immediate support.</p>';
            }
        }
    } catch (error) {
        console.error('Error loading crisis providers:', error);
    }
}

async function loadUniversityResources() {
    try {
        const response = await fetch('/api/university-resources');
        const resources = await response.json();
        
        const container = document.getElementById('university-resources-list');
        if (container) {
            container.innerHTML = resources.map(resource => `
                <div class="resource-card">
                    <h3>${resource.resource_name}</h3>
                    <p class="university-name">${resource.university_name}</p>
                    <p>${resource.description}</p>
                    <div class="resource-services">
                        ${resource.services.map(service => `<span class="service-tag">${service}</span>`).join('')}
                    </div>
                    <div class="resource-contact">
                        ${resource.contact_info.phone ? `<a href="tel:${resource.contact_info.phone}">📞 ${resource.contact_info.phone}</a>` : ''}
                        ${resource.contact_info.website ? `<a href="${resource.contact_info.website}" target="_blank">🌐 Website</a>` : ''}
                    </div>
                </div>
            `).join('');
        }
    } catch (error) {
        console.error('Error loading university resources:', error);
    }
}

function clearAllFilters() {
    const filters = [
        'specialty-filter', 'insurance-filter', 'language-filter', 
        'age-group-filter', 'telehealth-filter', 'sliding-scale-filter',
        'crisis-services-filter', 'lgbtq-affirming-filter'
    ];

    filters.forEach(filterId => {
        const filter = document.getElementById(filterId);
        if (filter) {
            if (filter.type === 'checkbox') {
                filter.checked = false;
            } else {
                filter.value = '';
            }
        }
    });

    window.blackDoctorsDirectory.applyFilters();
}

// Initialize the app when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    window.blackDoctorsDirectory = new BlackDoctorsDirectory();
});
