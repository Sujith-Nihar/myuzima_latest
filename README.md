# Mental Health Finder PoC

A proof-of-concept Rust/Axum web application that helps Chicago residents find mental health support through AI-powered matching and safety-first crisis intervention.

## 🎯 Purpose

This PoC demonstrates the core functionality for Dr. Kendra Outler's mental health accessibility initiative, designed to:

- Connect Chicago residents with appropriate mental health professionals
- Provide AI-powered provider matching based on user needs
- Implement comprehensive safety guardrails for crisis situations  
- Integrate with Chicago's open data ecosystem
- Support multiple languages and cultural competency needs

## 🛡️ Safety Features

**Crisis Detection Engine**: Multi-layered system that monitors for:
- Direct and indirect suicidal ideation
- Self-harm indicators
- Method-seeking behavior
- Crisis escalation patterns

**Immediate Intervention**: Automatic connection to:
- National Suicide Prevention Lifeline (988)
- Crisis Text Line (741741)
- Emergency services (911)
- Local Chicago crisis resources

## 🏗️ Architecture

```
├── src/
│   ├── models/          # Data structures
│   ├── services/        # Core business logic
│   │   ├── safety_engine.rs      # Crisis detection & intervention
│   │   ├── provider_matcher.rs   # AI-powered matching
│   │   ├── chicago_data.rs       # City data integration
│   │   └── chat_handler.rs       # Conversation management
│   ├── web/             # Axum web handlers
│   └── utils/           # Text analysis & crisis detection
├── templates/           # Askama HTML templates
├── static/              # CSS, JavaScript, assets
└── data/               # Sample provider data
```

## 🚀 Quick Start

1. **Install Rust** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```

2. **Clone and run**:
   ```bash
   cd mental-health-finder-poc
   cargo run
   ```

3. **Access the application**:
   - Main site: http://localhost:3000
   - Directory: http://localhost:3000/directory  
   - API health: http://localhost:3000/api/health

## 🔧 Configuration

Environment variables (optional). Create a `.env` in the project root or export in your shell. If not set, sensible defaults are used.

Key settings:
- `RUST_LOG` — Logging level (e.g., `info`, `debug`)
- `DATABASE_URL` — SQLite URL (default is a local file at `database/mental_health.db`)
- `RESYNC_ON_START` — Set to `1` to drop and recreate the provider table on startup
- `ENRICH_ON_START` — Set to `1` to attempt phone/website enrichment before insert
- `SUPPLEMENTAL_PROVIDERS_JSON` — Path to local supplemental providers JSON (default: `data/chicago_supplemental_providers.json`)

Example `.env` (Windows PowerShell uses `$env:VAR="..."` syntax when exporting inline):
```bash
RUST_LOG=info
ENRICH_ON_START=1
SUPPLEMENTAL_PROVIDERS_JSON=data/chicago_supplemental_providers.json
```

## 📊 Data Sources

- **Chicago Data Portal**: Real-time provider information
- **Supplemental JSON**: Verified local providers loaded from `data/chicago_supplemental_providers.json` (override with `SUPPLEMENTAL_PROVIDERS_JSON`)
- **Sample Data**: Curated provider records used if remote fetch fails
- **Crisis Resources**: National and local emergency contacts

## 🌐 API Endpoints

- `POST /api/chat` - AI chat interface
- `GET /api/health` - Health check
- `GET /api/providers` - Provider directory
- `GET /` - Home page
- `GET /directory` - Interactive directory
- `GET /about` - About page

## 🔒 Privacy & Compliance

- No PHI (Personal Health Information) stored
- Conversation data minimization
- Crisis events logged for safety review
- HIPAA-ready architecture (with appropriate hosting)

## 🧪 Testing Crisis Detection

**⚠️ For development testing only:**

```bash
curl -X POST http://localhost:3000/api/chat \
  -H "Content-Type: application/json" \
  -d '{"message": "I need help with anxiety", "conversation_id": null}'
```

## 📈 Production Deployment

For production deployment:

1. Use HIPAA-compliant hosting (if handling PHI)
2. Enable SSL/TLS encryption
3. Configure proper logging and monitoring
4. Set up database persistence
5. Implement user authentication (if required)

## 👥 Team

- **Dr. Kendra Outler, MD** - Project Lead & Medical Director
- **Development Team** - Technical implementation

## 📄 License

Built for myuzima.org mental health accessibility initiative.

---

**⚠️ Important Disclaimer**: This tool provides resource recommendations only. It is not a replacement for professional medical advice, diagnosis, or treatment. If you are experiencing a mental health emergency, please call 988 or 911 immediately.
