// Mental Health Finder - Home Page JavaScript
document.addEventListener('DOMContentLoaded', () => {
    // Floating Header Functionality
    const header = document.querySelector('.header');
    const headerSpacer = document.getElementById('header-spacer');
    
    if (header && headerSpacer) {
        let lastScrollY = window.scrollY;
        let ticking = false;
        
        function updateHeader() {
            const scrollY = window.scrollY;
            
            if (scrollY > 100) { // Show floating header after scrolling 100px
                header.classList.add('floating');
                headerSpacer.classList.add('active');
            } else {
                header.classList.remove('floating');
                headerSpacer.classList.remove('active');
            }
            
            lastScrollY = scrollY;
            ticking = false;
        }
        
        function requestTick() {
            if (!ticking) {
                requestAnimationFrame(updateHeader);
                ticking = true;
            }
        }
        
        window.addEventListener('scroll', requestTick, { passive: true });
    }

    // Smooth scrolling for anchor links
    const links = document.querySelectorAll('a[href^="#"]');
    links.forEach(link => {
        link.addEventListener('click', (e) => {
            e.preventDefault();
            const target = document.querySelector(link.getAttribute('href'));
            if (target) {
                target.scrollIntoView({
                    behavior: 'smooth',
                    block: 'start'
                });
            }
        });
    });

    // Crisis detection from URL parameters
    const urlParams = new URLSearchParams(window.location.search);
    if (urlParams.get('crisis') === 'true') {
        const crisisAlert = document.getElementById('crisis-alert');
        if (crisisAlert) {
            crisisAlert.style.display = 'block';
            crisisAlert.scrollIntoView({ behavior: 'smooth' });
        }
    }

    // Add animation classes on scroll
    const observerOptions = {
        threshold: 0.1,
        rootMargin: '0px 0px -50px 0px'
    };

    const observer = new IntersectionObserver((entries) => {
        entries.forEach(entry => {
            if (entry.isIntersecting) {
                entry.target.classList.add('fade-in');
            }
        });
    }, observerOptions);

    // Observe feature cards and steps
    const animateElements = document.querySelectorAll('.feature, .step, .stat');
    animateElements.forEach(el => observer.observe(el));
});