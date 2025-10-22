# Mental Health Finder PoC: Features Overview

## Core Mission

The Mental Health Finder is a proof-of-concept web application designed to connect residents of Chicago with mental health services. The primary goal is to provide a safe, accessible, and intelligent tool for finding the right mental health professional based on individual needs. This application is built with a "safety-first" philosophy, ensuring that users in crisis are immediately guided toward emergency resources.

## Key User Features

This section details the features available to the public users of the application.

### Finding a Mental Health Provider

The application offers a smart and user-friendly way to find mental health providers in Chicago.

*   **AI-Powered Matching:** Users can interact with a chat interface that asks questions about their needs. Based on their answers, the system uses AI to recommend the most suitable providers.
*   **Comprehensive Provider Directory:** A searchable and filterable directory of all available mental health providers.
*   **Detailed Filtering Options:** Users can narrow down their search for a provider based on:
    *   **Insurance:** Find providers who accept their insurance plan.
    *   **Specialty:** Look for professionals specializing in specific areas (e.g., anxiety, depression, family therapy).
    *   **Language:** Find providers who speak a specific language.
    *   **Cultural Competency:** Identify providers with experience and sensitivity to specific cultural backgrounds.

### Self-Assessments

To help users better understand their needs, the application provides self-assessment tools.

*   **Guided Questionnaires:** Users can take guided assessments for various mental health concerns. These are designed to help them identify their symptoms and needs in a structured way.
*   **Personalized Recommendations:** Based on the assessment results, the system can provide more personalized recommendations for providers and resources.

### Crisis Support and Safety

The application is designed to identify and respond to users experiencing a mental health crisis.

*   **Crisis Detection:** The chat system is equipped with a multi-layered crisis detection engine that monitors conversations for keywords and patterns related to:
    *   Suicidal thoughts or ideation.
    *   Self-harm.
    *   Discussions about methods of self-harm.
    *   Escalating crisis indicators.
*   **Immediate Intervention:** If a crisis is detected, the system automatically and immediately provides the user with contact information for:
    *   **National Suicide Prevention Lifeline (988)**
    *   **Crisis Text Line (741741)**
    *   **Emergency Services (911)**
    *   Local Chicago-based crisis resources.
*   **Disclaimer:** The application clearly states that it is not a replacement for professional medical advice and directs users to call 911 or 988 in an emergency.

## Data and Privacy

*   **Data Source:** Provider information is sourced from the City of Chicago's Data Portal, ensuring the data is up-to-date. The application also uses a sample set of curated provider data for this proof-of-concept.
*   **Privacy-Focused:** The system is designed to minimize data collection. It does not store Personal Health Information (PHI). Conversations are not stored long-term, and crisis events are logged for safety review purposes only. The architecture is designed to be HIPAA-ready.

This document will be updated as I continue to analyze the source code.

## Behind the Scenes: The Data Engine

The reliability of the provider directory is powered by an autonomous data integration system. This system ensures that the information presented to users is as accurate and current as possible.

*   **Automated Data Collection:** The application automatically connects to the City of Chicago's official open data portals to discover and download information about mental health service providers.
*   **Smart Data Processing:** The system uses an intelligent agent to clean and standardize the raw data from various sources. This includes:
    *   **Intelligent Inference:** The system can intelligently infer details that are not explicitly stated in the data, such as a provider's specialties, the age groups they serve, languages spoken, and whether they offer telehealth or crisis services. It can also enrich provider profiles by finding missing contact information (like phone numbers) from external sources.
    *   **Data Standardization:** It standardizes information like addresses and phone numbers to ensure consistency.
    *   **Deduplication:** It automatically identifies and removes duplicate provider listings.
*   **Regular Updates:** The data is refreshed automatically on a regular schedule, ensuring that the directory reflects the most current information available from the city.
*   **Data Quality Assurance:** The system includes several checks to validate the quality of the data, ensuring that only valid and complete provider profiles are displayed.

## User Interface and Experience

The application is designed to be welcoming, user-friendly, and easy to navigate. It consists of several key pages:

*   **Home Page:** Provides a clear introduction to the service, explains how it works, and offers an easy starting point for users to find help.
*   **Directory Page:** This is the core of the application, featuring:
    *   **Interactive Chat:** A prominent chat interface where users can describe their needs to the AI assistant. The chat includes quick-action buttons for common requests (e.g., "Anxiety Support," "Crisis Support").
    *   **Provider Directory:** A comprehensive list of all mental health providers.
    *   **Advanced Filtering:** Users can manually filter the provider list by specialty, insurance, language, provider gender, provider race/ethnicity, telehealth availability, and sliding scale fee options.
*   **About Page:** Offers information about the project's mission, the team behind it, and the data sources used.

The interface also includes "Admin Tools" for developers to enrich and debug the provider data directly from the web page.

## Technical Architecture

This section provides a factual overview of the technical components and technologies used in the project.

*   **Backend:**
    *   **Framework:** The application is built using Rust and the Axum web framework, chosen for its performance, safety, and modern asynchronous capabilities.
    *   **Web Server:** It runs on a Tokio-based asynchronous web server.
    *   **API:** A RESTful API is provided for all client-server communication, handling chat interactions, provider data retrieval, and assessments.
    *   **Templating:** HTML pages are rendered using the Askama template engine, which ensures that templates are type-safe and compiled into the final binary.

*   **Frontend:**
    *   **Languages:** The frontend is built with standard HTML5, CSS3, and vanilla JavaScript (ES6+), ensuring broad browser compatibility without relying on heavy frameworks.
    *   **Styling:** A clean, modern user interface is achieved with custom CSS.
    *   **Interactivity:** The client-side JavaScript handles the interactive chat, dynamic filtering of the provider directory, and communication with the backend API.

*   **Data Management:**
    *   **Primary Database:** The application uses a local SQLite database (`mental_health.db`) for storing provider information.
    *   **Data Scraping & Processing:** A Python-based scripting system is used to scrape data from the City of Chicago's open data portal, process it, and populate the database.
    *   **Data Fallback:** The system can also load provider data from a local CSV file (`sample_providers.csv`) as a fallback.

## External Data and Service Integrations

To provide a comprehensive and reliable service, the application integrates with several external data sources and services. This section lists all external dependencies.

### Primary Data Source

*   **City of Chicago Data Portal:** The core of the provider directory is sourced from the official City of Chicago open data portal. The application is designed to automatically discover and integrate mental health-related datasets from this source, ensuring the information is aligned with the city's official listings.

### Data Enrichment Services

*   **Google Search:** To enhance the quality of the provider directory, the application performs automated Google searches. This is used to find publicly available phone numbers and websites for providers when this information is missing from the original dataset. The process is automated and uses heuristics to identify the correct contact information.

### Crisis and Support Hotlines

The application provides direct links and contact information for nationally recognized crisis support services:

*   **988 Suicide & Crisis Lifeline:** The national hotline for immediate crisis support.
*   **Crisis Text Line:** The text-based crisis support service (text HOME to 741741).
*   **911 Emergency Services:** For immediate, life-threatening emergencies.
*   **Local Chicago/Cook County Crisis Lines:** Contact numbers for local crisis support services are also provided.
*   **Suicide Prevention Lifeline Chat:** A link to the web-based chat for the crisis lifeline.

### Third-Party Services and Content

*   **Google Fonts:** The application uses Google Fonts to ensure a consistent and modern design for its user interface.
*   **Google Maps:** For user convenience, each provider's address includes a link that opens the location directly in Google Maps.
*   **External Mental Health Resources:** The application's footer and "About" page link to reputable mental health organizations such as NAMI Chicago, the Chicago Department of Public Health, and Thresholds.
*   **BetterHelp:** A convenience link is provided in the directory's "Online Support" section for users who prefer online therapy platforms.

## Frontend End‑User Features (Client + Technical)

Below is a factual mapping of what users see in the browser and how it works under the hood. File paths refer to templates in `templates/` and JavaScript in `static/`.

### Global Layout, Navigation, and Safety Notices

*   **Client (non‑technical):** A consistent header with navigation to Home, Directory, and About, plus a prominent “Crisis: 988” link. The footer includes crisis resources, Chicago resources, an About blurb, and a legal disclaimer.
*   **Technical:** Implemented via Askama templates. Base layout in `templates/base.html` provides the header, optional `show_crisis_banner`, and footer. Styling is from `/static/style.css`. Fonts are loaded from Google Fonts (Inter). Pages extend `base.html`.

### Home Page

*   **Client (non‑technical):** Explains the service, offers a “Find Support Now” button to the directory, a “How It Works” section, and a privacy callout. If the URL includes `?crisis=true`, an alert banner is shown.
*   **Technical:** Template `templates/home.html`. Minimal inline script toggles the crisis alert based on `URLSearchParams`. Additional effects (smooth scroll, intersection observer animations) are in `static/app.js`.

### Directory: Conversational Finder (Chat)

*   **Client (non‑technical):** A chat where users describe their situation. Quick‑action buttons insert common requests. A typing indicator shows while the assistant finds matches. If a crisis is detected, an immediate help banner appears. Recommended providers then appear with call, website, map, and copy‑info actions.
*   **Technical:**
    * UI in `templates/directory.html`. Behavior in `static/directory.js`.
    * Sends messages to the backend `POST /api/chat` with `message`, optional `conversation_id`, and `user_context` (location="Chicago", optional `zipcode`, `language_preference`).
    * Expects JSON response including `conversation_id`, `message` (HTML‑formatted text), `providers` (if any), and crisis fields like `escalation_level` and `requires_human_intervention` used to display the crisis banner.
    * Provider results are rendered dynamically with match score, contact actions, features (Telehealth, Sliding Scale, Crisis Services), specialties, languages, optional availability, and distance if `distance_miles` is present.

### Directory: Language Selector and Zip Code

*   **Client (non‑technical):** Users can pick English, Español, or Français to localize common UI text. They can optionally enter a ZIP code to improve local recommendations.
*   **Technical:** Language selector updates UI strings via `getTranslation()` in `static/directory.js` (lightweight inline translations). The selected language is sent in `user_context.language_preference` with chat messages. ZIP code is validated as 5 digits and appended to the outgoing message for server‑side matching.

### Directory: Quick Actions

*   **Client (non‑technical):** One‑click buttons to prefill common requests (e.g., Anxiety Support, Depression Help, Crisis Support).
*   **Technical:** Buttons have `data-message` attributes; `static/directory.js` inserts the text into the input field and enables the send button.

### Directory: Immediate Help and Crisis Banner

*   **Client (non‑technical):** If a crisis is detected, a banner appears with direct links to call 988, text 741741, or dial 911. Users can click “Continue to Find Support.” A separate “Immediate Help” section with hotline and online support appears when provider results are visible.
*   **Technical:**
    * Crisis banner HTML in `templates/directory.html` toggled by `static/directory.js` when the chat response includes high `escalation_level` or `requires_human_intervention`.
    * “Immediate Help” section becomes visible alongside provider results. Includes links to `tel:` and `sms:` protocols and external crisis chat.

### Directory: Browse All Providers (Manual Filters)

*   **Client (non‑technical):** Users can browse and filter all providers by specialty, insurance, language, provider gender and race/ethnicity, and toggle Telehealth or Sliding Scale.
*   **Technical:** The full provider list is preloaded via `GET /api/providers` on page load (`loadAllProviders()` in `static/directory.js`). Filters operate client‑side by toggling card visibility against the in‑memory provider array. The server also exposes `GET /api/providers/search`, which is not currently called by the UI.

### Provider Cards: Actions and Enhancements

*   **Client (non‑technical):** Each recommended provider card includes actions: Call, Visit Website, View on Map, Copy Info, and sometimes Book Appointment or show Crisis Line/Walk‑in/Telehealth notes.
*   **Technical:**
    * Phone action uses digits‑only `tel:` links; website links open in a new tab; map links use Google Maps search URLs with encoded clinic name and address.
    * “Book Appointment” appears if a known booking URL is detected (`getKnownBookingUrls()`) or for PsychologyToday profiles (contact link heuristic).
    * “Copy Info” uses the Clipboard API with a textarea fallback and shows a toast notification (`showToast()`).

### Optional Self‑Assessments (PHQ‑9, GAD‑7, DSM‑5 Level 1)

*   **Client (non‑technical):** After initial chat, users can optionally take standardized screenings. A modal guides them through questions with progress indicators and shows a results summary with severity, recommendations, and suggested specialties.
*   **Technical:**
    * Implemented in `static/assessment.js` (class `AssessmentManager`).
    * Loads form structures via `GET /api/assessment/form/:assessment_type` where types include `PHQ9`, `GAD7`, and `DSM5Level1` (backend also supports `PCL5`).
    * Submits responses via `POST /api/assessment/submit` with `{ conversation_id, assessment_type, responses }` (Likert scores).
    * Backend response includes `{ result, matches }`. The frontend renders the `result` (expects fields like `score`, `interpretation`, `suggested_specialties`, `urgency_level`) and provides a one‑click path to find providers based on suggested specialties.

### Admin Tools (Visible Section)

*   **Client (non‑technical):** A collapsible “Admin Tools” section on the directory page with buttons to “Enrich Provider Data” and “Debug Provider Data”. These are intended for internal/data‑quality use.
*   **Technical:**
    * Enrichment triggers `POST /api/enrich` to augment providers with phone numbers and select directory data; the UI shows status and reloads providers.
    * Debug fetches `GET /api/debug/providers` and renders quick analytics (counts and samples for phone/website coverage).

### Static Standalone Page

*   **Client (non‑technical):** A lightweight static demo page provides a self‑contained chat + results experience.
*   **Technical:** Served as `static/index.html` with `static/app.js`; used primarily for a minimal static showcase vs. the templated pages.

## External Assets and Links Referenced in Frontend HTML

These URLs/protocols are directly referenced in templates/static HTML:

*   **Google Fonts (Inter):** `https://fonts.googleapis.com`, `https://fonts.gstatic.com`
*   **Crisis/Emergency protocols:** `tel:988`, `sms:741741`, `tel:911`, local crisis lines (e.g., `tel:18003459049`)
*   **Crisis chat:** `https://suicidepreventionlifeline.org/chat/`
*   **External resources:**
    * `https://www.nami.org/State-Organizations/NAMI-Chicago`
    * `https://www.chicago.gov/city/en/depts/cdph/supp_info/behavioral-health.html`
    * `https://www.thresholds.org/`
    * `https://www.cookcountyhealth.org/services/behavioral-health/`
    * `https://myuzima.org`
    * `https://www.betterhelp.com/`
*   **Maps:** Google Maps search URLs like `https://www.google.com/maps/search/?api=1&query={encoded clinic + address}`
*   **Known booking/contact directories (heuristics in JS):** Links for providers such as Chicago Dept. of Public Health, Northwestern Medicine, Rush, UChicago Medicine, Howard Brown Health, Thresholds, Metropolitan Family Services, and PsychologyToday profile contact pages.

## Backend APIs the Frontend Calls

The following endpoints are invoked by the browser JavaScript:

*   `POST /api/chat` (from `static/directory.js`)
    * **Request:** `{ message, conversation_id?, user_context: { location: 'Chicago', zipcode?, language_preference } }`
    * **Response (used fields):** `{ conversation_id, message, providers?, escalation_level?, requires_human_intervention? }`

*   `GET /api/providers` (initial load of full directory for client‑side filtering)

*   `GET /api/assessment/form/:assessment_type` (loads question structures for `PHQ9`, `GAD7`, `DSM5Level1`; backend also supports `PCL5`)

*   `POST /api/assessment/submit`
    * **Request:** `{ conversation_id, assessment_type, responses: { question_id: { Likert: number } } }`
    * **Response:** `{ result, matches }` (UI renders `result` and may use `matches` for follow‑ups)

*   `POST /api/enrich` (Admin Tools)

*   `GET /api/debug/providers` (Admin Tools)

Additional backend endpoints exist but are not currently called by the frontend UI: `GET /api/providers/search`, `GET /api/providers/stats`, `POST /api/providers/sync`, `POST /api/refresh-contacts`, and `GET /api/health`.

## Rendering and Asset Delivery

*   **Templating:** Pages are rendered server‑side using Askama templates (`home.html`, `directory.html`, `about.html`) composed atop `base.html`.
*   **Static assets:** Served under `/static` (e.g., `style.css`, `app.js`, `directory.js`, `assessment.js`).
*   **Routing:** Axum routes are defined in Rust (`src/web/routes.rs`), with handlers in `src/web/handlers.rs`.
