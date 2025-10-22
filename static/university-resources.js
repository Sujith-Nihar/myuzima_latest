/**
 * University Resources System
 * Manages university mental health resources, student parent support, and crisis services
 */

class UniversityResourcesSystem {
    constructor() {
        this.resources = [];
        this.filteredResources = [];
        this.currentFilters = {
            university: '',
            service: '',
            population: ''
        };
        
        this.initializeEventListeners();
        this.loadUniversityResources();
    }

    initializeEventListeners() {
        // Modal close events
        document.addEventListener('click', (e) => {
            if (e.target.classList.contains('modal-close') || e.target.classList.contains('modal')) {
                this.closeModal();
            }
        });
    }

    async loadUniversityResources() {
        try {
            const response = await fetch('/api/university-resources');
            this.resources = await response.json();
            this.filteredResources = [...this.resources];
            this.displayResources();
        } catch (error) {
            console.error('Error loading university resources:', error);
            this.showError('Failed to load university resources');
            // Fallback to mock data
            this.loadMockResources();
        }
    }

    loadMockResources() {
        this.resources = [
            {
                id: 'uchicago_counseling',
                university_name: 'University of Chicago',
                resource_name: 'Student Counseling Service',
                description: 'Confidential counseling and psychiatric services for UChicago students.',
                target_populations: ['Students'],
                services_offered: ['Individual Therapy', 'Group Therapy', 'Crisis Intervention'],
                contact_info: '(773) 702-9809',
                website: 'https://wellness.uchicago.edu/services/student-counseling-service/',
                last_updated: new Date().toISOString()
            },
            {
                id: 'northwestern_caps',
                university_name: 'Northwestern University',
                resource_name: 'Counseling and Psychological Services (CAPS)',
                description: 'Mental health services, crisis support, and workshops for Northwestern students.',
                target_populations: ['Students'],
                services_offered: ['Individual Counseling', 'Group Counseling', 'Psychiatric Services'],
                contact_info: '(847) 491-2151',
                website: 'https://www.northwestern.edu/caps/',
                last_updated: new Date().toISOString()
            },
            {
                id: 'depaul_uhs',
                university_name: 'DePaul University',
                resource_name: 'University Counseling Services',
                description: 'Confidential mental health services for DePaul students, including support for student parents.',
                target_populations: ['Students', 'Student Parents'],
                services_offered: ['Individual Counseling', 'Group Counseling', 'Workshops'],
                contact_info: '(773) 325-7779',
                website: 'https://resources.depaul.edu/university-counseling-services/Pages/default.aspx',
                last_updated: new Date().toISOString()
            },
            {
                id: 'loyola_counseling',
                university_name: 'Loyola University Chicago',
                resource_name: 'Student Wellness Center',
                description: 'Comprehensive mental health and wellness services for Loyola students.',
                target_populations: ['Students', 'Graduate Students'],
                services_offered: ['Individual Therapy', 'Group Therapy', 'Crisis Support'],
                contact_info: '(773) 508-2530',
                website: 'https://www.luc.edu/wellness/',
                last_updated: new Date().toISOString()
            },
            {
                id: 'uic_counseling',
                university_name: 'University of Illinois Chicago',
                resource_name: 'Counseling Center',
                description: 'Mental health services for UIC students, including specialized support for diverse populations.',
                target_populations: ['Students', 'International Students', 'LGBTQ+ Students'],
                services_offered: ['Individual Counseling', 'Group Therapy', 'Psychiatric Services'],
                contact_info: '(312) 996-3490',
                website: 'https://counseling.uic.edu/',
                last_updated: new Date().toISOString()
            },
            {
                id: 'columbia_counseling',
                university_name: 'Columbia College Chicago',
                resource_name: 'Student Health and Support Services',
                description: 'Mental health and wellness services for Columbia College students.',
                target_populations: ['Students'],
                services_offered: ['Individual Counseling', 'Crisis Intervention', 'Workshops'],
                contact_info: '(312) 369-7295',
                website: 'https://www.colum.edu/student-life/health-and-wellness/',
                last_updated: new Date().toISOString()
            }
        ];
        
        this.filteredResources = [...this.resources];
        this.displayResources();
    }

    filterResources() {
        const universityFilter = document.getElementById('university-filter').value;
        const serviceFilter = document.getElementById('service-filter').value;
        const populationFilter = document.getElementById('population-filter').value;

        this.currentFilters = {
            university: universityFilter,
            service: serviceFilter,
            population: populationFilter
        };

        this.filteredResources = this.resources.filter(resource => {
            const matchesUniversity = !universityFilter || 
                resource.university_name.toLowerCase().includes(universityFilter.toLowerCase());
            
            const matchesService = !serviceFilter || 
                resource.services_offered.some(service => 
                    service.toLowerCase().includes(serviceFilter.toLowerCase())
                );
            
            const matchesPopulation = !populationFilter || 
                resource.target_populations.some(population => 
                    population.toLowerCase().includes(populationFilter.toLowerCase())
                );

            return matchesUniversity && matchesService && matchesPopulation;
        });

        this.displayResources();
    }

    displayResources() {
        const grid = document.getElementById('university-resources-grid');
        
        if (this.filteredResources.length === 0) {
            grid.innerHTML = `
                <div class="no-results">
                    <h3>No resources found</h3>
                    <p>Try adjusting your filters to see more results.</p>
                </div>
            `;
            return;
        }

        grid.innerHTML = this.filteredResources.map(resource => `
            <div class="university-resource-card">
                <div class="resource-header">
                    <h3>${resource.university_name}</h3>
                    <div class="resource-badge">${resource.target_populations.length} Population${resource.target_populations.length > 1 ? 's' : ''}</div>
                </div>
                
                <div class="resource-content">
                    <h4>${resource.resource_name}</h4>
                    <p class="resource-description">${resource.description}</p>
                    
                    <div class="target-populations">
                        <h5>Target Populations:</h5>
                        <div class="population-tags">
                            ${resource.target_populations.map(population => `
                                <span class="population-tag">${population}</span>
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
                </div>

                <div class="resource-footer">
                    <div class="contact-info">
                        <div class="contact-item">
                            <strong>Phone:</strong> ${resource.contact_info}
                        </div>
                        <div class="contact-item">
                            <strong>Website:</strong> 
                            <a href="${resource.website}" target="_blank" class="website-link">Visit Website</a>
                        </div>
                    </div>
                    
                    <div class="resource-actions">
                        <button class="btn btn-primary" onclick="universitySystem.contactResource('${resource.id}')">
                            Contact
                        </button>
                        <button class="btn btn-outline" onclick="universitySystem.viewDetails('${resource.id}')">
                            View Details
                        </button>
                    </div>
                </div>
            </div>
        `).join('');
    }

    contactResource(resourceId) {
        const resource = this.resources.find(r => r.id === resourceId);
        if (resource) {
            // In a real implementation, this would open a contact form or initiate a call
            this.showSuccess(`Contacting ${resource.resource_name}...`);
        }
    }

    viewDetails(resourceId) {
        const resource = this.resources.find(r => r.id === resourceId);
        if (resource) {
            window.open(resource.website, '_blank');
        }
    }

    showChildcareResources() {
        const modal = document.getElementById('childcare-modal');
        const content = document.getElementById('childcare-content');
        
        content.innerHTML = `
            <div class="childcare-resources">
                <div class="resource-category">
                    <h3>On-Campus Childcare</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>University of Chicago - Child Development Center</h4>
                            <p>Full-time and part-time childcare for children 6 weeks to 5 years</p>
                            <div class="resource-details">
                                <div class="detail">Cost: Sliding scale based on family income</div>
                                <div class="detail">Hours: 7:30 AM - 6:00 PM</div>
                                <div class="detail">Contact: (773) 702-1234</div>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>Northwestern University - Early Childhood Center</h4>
                            <p>High-quality early childhood education and care</p>
                            <div class="resource-details">
                                <div class="detail">Cost: Student discount available</div>
                                <div class="detail">Hours: 7:00 AM - 6:00 PM</div>
                                <div class="detail">Contact: (847) 491-2345</div>
                            </div>
                        </div>
                    </div>
                </div>
                
                <div class="resource-category">
                    <h3>Off-Campus Childcare Resources</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>Chicago Childcare Resource & Referral</h4>
                            <p>Free referral service to help find quality childcare</p>
                            <div class="resource-details">
                                <div class="detail">Service: Free childcare referrals</div>
                                <div class="detail">Coverage: All of Cook County</div>
                                <div class="detail">Contact: (312) 456-7890</div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        `;
        
        modal.style.display = 'block';
    }

    showFinancialResources() {
        const modal = document.getElementById('financial-modal');
        const content = document.getElementById('financial-content');
        
        content.innerHTML = `
            <div class="financial-resources">
                <div class="resource-category">
                    <h3>Emergency Funds</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>Student Emergency Fund - University of Chicago</h4>
                            <p>Emergency financial assistance for unexpected expenses</p>
                            <div class="resource-details">
                                <div class="detail">Amount: Up to $2,000 per academic year</div>
                                <div class="detail">Eligibility: Enrolled students with demonstrated need</div>
                                <div class="detail">Contact: (773) 702-3456</div>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>Parent Student Emergency Fund - DePaul University</h4>
                            <p>Specialized emergency funds for student parents</p>
                            <div class="resource-details">
                                <div class="detail">Amount: Up to $1,500 per semester</div>
                                <div class="detail">Eligibility: Student parents with children under 18</div>
                                <div class="detail">Contact: (773) 325-4567</div>
                            </div>
                        </div>
                    </div>
                </div>
                
                <div class="resource-category">
                    <h3>Scholarships & Grants</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>Student Parent Scholarship Program</h4>
                            <p>Merit-based scholarships for student parents</p>
                            <div class="resource-details">
                                <div class="detail">Amount: $1,000 - $5,000 per year</div>
                                <div class="detail">Eligibility: Student parents with 3.0+ GPA</div>
                                <div class="detail">Deadline: March 1st annually</div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        `;
        
        modal.style.display = 'block';
    }

    showHousingResources() {
        const modal = document.getElementById('housing-modal');
        const content = document.getElementById('housing-content');
        
        content.innerHTML = `
            <div class="housing-resources">
                <div class="resource-category">
                    <h3>Family Housing</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>University of Chicago - Family Housing</h4>
                            <p>Dedicated family housing units with playgrounds and family services</p>
                            <div class="resource-details">
                                <div class="detail">Units: 1-3 bedroom apartments</div>
                                <div class="detail">Amenities: Playground, laundry, parking</div>
                                <div class="detail">Contact: (773) 702-5678</div>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>UIC - Family Housing</h4>
                            <p>Family-friendly housing with childcare services nearby</p>
                            <div class="resource-details">
                                <div class="detail">Units: 2-4 bedroom apartments</div>
                                <div class="detail">Amenities: Community center, playground</div>
                                <div class="detail">Contact: (312) 996-5678</div>
                            </div>
                        </div>
                    </div>
                </div>
                
                <div class="resource-category">
                    <h3>Housing Assistance</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>Student Parent Housing Assistance</h4>
                            <p>Help with housing applications and landlord negotiations</p>
                            <div class="resource-details">
                                <div class="detail">Service: Free housing assistance</div>
                                <div class="detail">Support: Application help, lease review</div>
                                <div class="detail">Contact: (312) 789-0123</div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        `;
        
        modal.style.display = 'block';
    }

    showSupportGroups() {
        const modal = document.getElementById('support-groups-modal');
        const content = document.getElementById('support-groups-content');
        
        content.innerHTML = `
            <div class="support-groups">
                <div class="resource-category">
                    <h3>Student Parent Support Groups</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>University of Chicago - Student Parent Network</h4>
                            <p>Weekly support group meetings and social events</p>
                            <div class="resource-details">
                                <div class="detail">Schedule: Tuesdays 6:00 PM - 7:30 PM</div>
                                <div class="detail">Location: Student Activities Center</div>
                                <div class="detail">Contact: (773) 702-6789</div>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>DePaul University - Parent Student Association</h4>
                            <p>Peer support and resource sharing for student parents</p>
                            <div class="resource-details">
                                <div class="detail">Schedule: Thursdays 5:30 PM - 7:00 PM</div>
                                <div class="detail">Location: Lincoln Park Campus</div>
                                <div class="detail">Contact: (773) 325-6789</div>
                            </div>
                        </div>
                    </div>
                </div>
                
                <div class="resource-category">
                    <h3>Online Support Communities</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>Chicago Student Parents Facebook Group</h4>
                            <p>Online community for student parents across Chicago universities</p>
                            <div class="resource-details">
                                <div class="detail">Platform: Facebook</div>
                                <div class="detail">Members: 500+ student parents</div>
                                <div class="detail">Activity: Daily posts and support</div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        `;
        
        modal.style.display = 'block';
    }

    showUniversityCrisisLines() {
        const modal = document.getElementById('crisis-lines-modal');
        const content = document.getElementById('crisis-lines-content');
        
        content.innerHTML = `
            <div class="crisis-lines">
                <div class="resource-category">
                    <h3>University Crisis Hotlines</h3>
                    <div class="resource-list">
                        <div class="resource-item">
                            <h4>University of Chicago</h4>
                            <div class="crisis-contact">
                                <a href="tel:7737029809" class="crisis-phone">(773) 702-9809</a>
                                <span class="crisis-hours">24/7 Crisis Line</span>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>Northwestern University</h4>
                            <div class="crisis-contact">
                                <a href="tel:8474912151" class="crisis-phone">(847) 491-2151</a>
                                <span class="crisis-hours">24/7 Crisis Line</span>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>DePaul University</h4>
                            <div class="crisis-contact">
                                <a href="tel:7733257779" class="crisis-phone">(773) 325-7779</a>
                                <span class="crisis-hours">24/7 Crisis Line</span>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>Loyola University Chicago</h4>
                            <div class="crisis-contact">
                                <a href="tel:7735082530" class="crisis-phone">(773) 508-2530</a>
                                <span class="crisis-hours">24/7 Crisis Line</span>
                            </div>
                        </div>
                        <div class="resource-item">
                            <h4>University of Illinois Chicago</h4>
                            <div class="crisis-contact">
                                <a href="tel:3129963490" class="crisis-phone">(312) 996-3490</a>
                                <span class="crisis-hours">24/7 Crisis Line</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        `;
        
        modal.style.display = 'block';
    }

    findNearbyResources() {
        // In a real implementation, this would use geolocation to find nearby resources
        this.showSuccess('Finding resources near your location...');
    }

    scheduleAppointment() {
        // In a real implementation, this would open a scheduling interface
        this.showSuccess('Opening appointment scheduler...');
    }

    emergencyContact() {
        // Redirect to crisis resources
        window.location.href = 'tel:988';
    }

    contactSupport() {
        // In a real implementation, this would open a contact form or chat
        this.showSuccess('Connecting you with a mental health coordinator...');
    }

    closeModal() {
        const modals = document.querySelectorAll('.modal');
        modals.forEach(modal => {
            modal.style.display = 'none';
        });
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
function showChildcareResources() {
    window.universitySystem.showChildcareResources();
}

function showFinancialResources() {
    window.universitySystem.showFinancialResources();
}

function showHousingResources() {
    window.universitySystem.showHousingResources();
}

function showSupportGroups() {
    window.universitySystem.showSupportGroups();
}

function showUniversityCrisisLines() {
    window.universitySystem.showUniversityCrisisLines();
}

function closeModal() {
    window.universitySystem.closeModal();
}

// Initialize the system when the page loads
document.addEventListener('DOMContentLoaded', () => {
    window.universitySystem = new UniversityResourcesSystem();
});
