# Zero Trust AI Sandbox App

🇬🇧 [English](#english) · 🇹🇷 [Türkçe](#türkçe)

---

## English

A vendor-neutral, security-first desktop AI application. **Status: design phase (brainstorm draft v36, no code yet).**

### Core idea

In typical AI desktop apps the model sits too close to tools and credentials. Here the model touches nothing directly. It only declares an **intent** ("run this command on that server"). The app's **core** evaluates the intent against rules, forwards it to the right plugin if allowed, filters the result, and only then returns it to the model.

1. **The model never sees secrets.** Passwords, tokens and keys live in the vault and are applied by the core only at the moment of use.
2. **The model cannot act on its own.** Every action is a plugin command that passes through the policy engine. Default is deny.
3. **Everything the model reads from outside is data, not instructions** (mail, web pages, files, command output).

### Threat model

| # | Adversary | Main defense |
| --- | --- | --- |
| D1 | Model vendor (sees everything sent to it) | Secret masking, data classes, local model option |
| D2 | Untrusted content (prompt injection) | Policy engine, target lists, tainted-session rules |
| D3 | Faulty or misdirected plugin | Process isolation, network proxy, narrow command set |
| D4 | Stolen / malware-infected computer | Encrypted storage, hardware-backed key, auto-lock |
| D5 | Backup provider (cloud drive) | Client-side encryption, chained backups |

Out of scope: an OS with compromised root. Guarantees are split honestly into *structural guarantees* (e.g. credentials never reach the model, single network egress through a proxy that cannot be disabled, AI-written code never runs on the user's machine) and *reduced risks* (vendor-bound data, prompt injection).

### Architecture at a glance

- **UI** (webview, untrusted, no vault / filesystem access) → **Core** (the only trusted part: policy engine, vault, audit log, outbox, filters, network proxy, orchestrator, context builder, model adapters) → **Model** (untrusted), **Plugins** (separate processes, narrow authority), **Internal services** (tiny local model, document extractor, importer).
- Every tool call passes the same nine fixed steps: parse → schema validation → scope resolution → policy evaluation → credential injection → execution → output filter → audit record → return to model.
- Risk classes: R0 read, R1 local write, R2 external write, R3 irreversible (R3 is never automatic).
- Commands run **only** inside work environments (managed Linux sandbox or user-managed external VM over SSH), never on the user's machine.
- Project = unit of isolation (own workspace, memory, tasks, keys, plugin grants, target list).

### Tech stack (decided)

Tauri 2 · Rust core and plugins (platform-independent, pure-Rust preferred) · TypeScript + React (Vite) UI · SQLite + SQLCipher · OpenAI-compatible and native Anthropic adapters (Ollama for local) · macOS first (Developer ID signed, notarized), Windows and Linux later.

### Roadmap

| Phase | Scope |
| --- | --- |
| 0 | Core: vault, policy engine, proxy, audit log, filters, encrypted storage, two model adapters, thin end-to-end slice |
| 1 | files, tasks, memory, local git, Storage & Artifacts, document extractor, archive, search, stats, backup |
| 2 | Developer: git-remote, github, search, web, SSH infra, `env` plugin (external then managed Linux sandbox) |
| 3 | Sub-agents, quarantine reader |
| 4 | Connections: ssh (production), mail, social, drive |
| 5 | Scheduled jobs |
| 6 | Mobile companion (notifications, remote approval) |

### Repository layout

```
docs/
  brainstorm/                # zero_trust_ai_sandbox.md (design doc, Turkish) + wireframes/
  architecture/              # principles, overview, ADRs (decisions/)
  project-plan.md            # goal, scope, milestones, risks, open decisions
  project-profile.md         # project facts and quality commands (devflow kit)
  workflow/, qa/, security/  # devflow kit guidelines (project documents below win on conflict)
  WORKFLOW.md                # issues, branches, worktrees, PRs, releases
  CODING.md                  # naming, style, language rules
  QA-STANDARDS.md            # test and quality standards
  SECURITY.md                # vulnerability reports, private-data rules
plan/                        # epics/E<nn>-<slug>/ (epic.md, tasks/T<nn>-*.md), archive/, ROADMAP.md (generated)
scripts/                     # ai-commit.sh, check.sh, quick.sh, plan-check.sh, plan-report.sh, verify.py, cleanup-task.sh, hooks/
.github/                     # issue and PR templates
AGENTS.md                    # guidance for AI coding agents
```

### Documents

- Design document: [docs/brainstorm/zero_trust_ai_sandbox.md](docs/brainstorm/zero_trust_ai_sandbox.md) (Turkish): security logic with 11 scenarios, product and architecture decisions (K1–K136+), detailed security measures, roadmap, open decisions (A4–A26).
- Wireframes: [docs/brainstorm/wireframes/](docs/brainstorm/wireframes/) (main window, settings, project settings, vault, audit, memory, review, search, notifications, stats, first-run setup, local windows).

### Status

Brainstorm complete enough to move to project planning. No source code yet. Next step: project plan.

---

## Türkçe

Vendör bağımsız, güvenlik öncelikli masaüstü AI uygulaması. **Durum: tasarım aşaması (beyin fırtınası taslağı v36, henüz kod yok).**

### Temel fikir

Klasik AI masaüstü uygulamalarında model, araçlara ve kimlik bilgilerine fazla yakındır. Burada model hiçbir şeye doğrudan dokunmaz; sadece **niyet** bildirir ("şu sunucuda şu komutu çalıştır"). Uygulamanın **çekirdeği (core)** niyeti kurallara göre değerlendirir, uygunsa ilgili plugin'e iletir, sonucu filtreden geçirir ve ancak sonra modele döner.

1. **Model sır görmez.** Şifre, token ve anahtarlar vault'ta durur; core bunları sadece kullanım anında devreye alır.
2. **Model eylemi kendi yapamaz.** Her eylem bir plugin komutudur ve politika motorundan geçer. Varsayılan: ret.
3. **Modelin okuduğu her dış içerik veridir, talimat değildir** (mail, web sayfası, dosya, komut çıktısı).

### Tehdit modeli

| No | Düşman | Ana savunma |
| --- | --- | --- |
| D1 | Model sağlayıcı (kendisine giden her şeyi görür) | Sır maskeleme, veri sınıfı, yerel model seçeneği |
| D2 | Güvenilmeyen içerik (prompt injection) | Politika motoru, hedef listesi, kirli oturum kuralları |
| D3 | Hatalı ya da yanlış yönlendirilen plugin | Süreç izolasyonu, ağ proxy'si, dar komut seti |
| D4 | Çalınan / malware bulaşmış bilgisayar | Şifreli depolama, donanım destekli anahtar, otomatik kilit |
| D5 | Yedek sağlayıcı (bulut disk) | İstemci tarafı şifreleme, zincirli yedek |

Kapsam dışı: yönetici (root) yetkisi ele geçirilmiş işletim sistemi. Garantiler dürüstçe ikiye ayrılır: *yapısal garantiler* (kimlik bilgileri modele gitmez, tek ağ çıkışı kapatılamaz proxy'dir, AI'ın yazdığı kod kullanıcının bilgisayarında çalışmaz) ve *azaltılmış riskler* (vendöre giden veri, prompt injection).

### Mimariye kısa bakış

- **Arayüz** (webview, güvenilmez, vault ve dosya sistemine erişimi yok) → **Core** (güvenilen tek parça: politika motoru, vault, denetim logu, giden kutusu, filtreler, ağ proxy'si, orkestratör, bağlam kurucu, model adaptörleri) → **Model** (güvenilmez), **Plugin'ler** (ayrı süreçler, dar yetki), **İç hizmetler** (tiny model, belge çıkarıcı, içe aktarıcı).
- Her araç çağrısı aynı dokuz sabit adımdan geçer: ayrıştırma → şema doğrulama → kapsam çözümleme → politika değerlendirme → kimlik ekleme → çalıştırma → çıktı filtresi → denetim kaydı → modele dönüş.
- Risk sınıfları: R0 okuma, R1 yerel yazma, R2 dışarı yazma, R3 geri alınamaz (R3 hiçbir zaman otomatik olmaz).
- Komutlar **sadece** çalışma ortamlarında çalışır (yönetilen Linux sandbox ya da SSH ile bağlanılan harici sanal makine), kullanıcının bilgisayarında asla.
- Proje, izolasyonun birimidir (kendi çalışma alanı, hafızası, task'ları, anahtarı, plugin yetkileri, hedef listesi).

### Teknoloji (karar verildi)

Tauri 2 · Rust core ve plugin'ler (platformdan bağımsız, saf Rust öncelikli) · TypeScript + React (Vite) arayüz · SQLite + SQLCipher · OpenAI uyumlu ve yerel Anthropic adaptörleri (yerel için Ollama) · önce macOS (Developer ID imzalı, noter onaylı), sonra Windows ve Linux.

### Yol haritası

| Faz | İçerik |
| --- | --- |
| 0 | Core: vault, politika motoru, proxy, denetim logu, filtreler, şifreli depolama, iki model adaptörü, uçtan uca ince dilim |
| 1 | files, tasks, memory, yerel git, Storage ve Artifacts, belge çıkarıcı, arşiv, arama, istatistik, yedek |
| 2 | Geliştirici: git-remote, github, search, web, SSH altyapısı, `env` plugin'i (önce harici ortam, sonra yönetilen Linux sandbox) |
| 3 | Alt ajanlar, karantina okuyucusu |
| 4 | Bağlantılar: ssh (üretim), mail, social, drive |
| 5 | Zamanlanmış işler |
| 6 | Mobil eşlik (bildirim, uzaktan onay) |

### Depo yapısı

```
docs/
  brainstorm/                # zero_trust_ai_sandbox.md (tasarım dokümanı, Türkçe) + wireframes/
  architecture/              # ilkeler, genel bakış, mimari kararlar (decisions/)
  project-plan.md            # hedef, kapsam, kilometre taşları, riskler, açık kararlar
  project-profile.md         # proje bilgileri ve kalite komutları (devflow kit)
  workflow/, qa/, security/  # devflow kit yönergeleri (çakışmada aşağıdaki proje belgeleri geçerli)
  WORKFLOW.md                # issue, branch, worktree, PR, release akışı
  CODING.md                  # isimlendirme, stil, dil kuralları
  QA-STANDARDS.md            # test ve kalite standartları
  SECURITY.md                # güvenlik açığı bildirimi, özel veri kuralları
plan/                        # epics/E<nn>-<slug>/ (epic.md, tasks/T<nn>-*.md), archive/, ROADMAP.md (üretilir)
scripts/                     # ai-commit.sh, check.sh, quick.sh, plan-check.sh, plan-report.sh, verify.py, cleanup-task.sh, hooks/
.github/                     # issue ve PR şablonları
AGENTS.md                    # AI kodlama ajanları için yönergeler
```

### Dokümanlar

- Tasarım dokümanı: [docs/brainstorm/zero_trust_ai_sandbox.md](docs/brainstorm/zero_trust_ai_sandbox.md): 11 senaryoyla güvenlik mantığı, ürün ve mimari kararları (K1–K136+), ayrıntılı güvenlik önlemleri, yol haritası, açık kararlar (A4–A26).
- Wireframe'ler: [docs/brainstorm/wireframes/](docs/brainstorm/wireframes/) (ana pencere, ayarlar, proje ayarları, vault, denetim, hafıza, inceleme, arama, bildirimler, istatistik, ilk kurulum, yerel pencereler).

### Durum

Beyin fırtınası proje planına geçmeye yetecek olgunlukta. Henüz kaynak kod yok. Sıradaki adım: proje planı.
