// Floating Header Functionality
document.addEventListener('DOMContentLoaded', () => {
    const header = document.querySelector('.header');
    const headerSpacer = document.getElementById('header-spacer');
    
    if (header && headerSpacer) {
        let lastScrollY = window.scrollY;
        let ticking = false;
        
        // Detect if device is mobile
        const isMobile = window.innerWidth <= 768;
        
        function updateHeader() {
            const scrollY = window.scrollY;
            // Use smaller threshold on mobile for better UX
            const threshold = isMobile ? 50 : 100;
            
            if (scrollY > threshold) {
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
        
        // Use passive listeners for better mobile performance
        window.addEventListener('scroll', requestTick, { passive: true });
        
        // Handle orientation change on mobile
        window.addEventListener('orientationchange', () => {
            // Small delay to allow orientation change to complete
            setTimeout(() => {
                updateHeader();
            }, 100);
        });
        
        // Handle resize events
        window.addEventListener('resize', () => {
            // Update mobile detection
            const newIsMobile = window.innerWidth <= 768;
            if (newIsMobile !== isMobile) {
                updateHeader();
            }
        });
    }
});
