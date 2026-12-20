# Zero Trust AI Sandbox App

🇬🇧 [English](#english) · 🇹🇷 [Türkçe](#türkçe)

---

## English

A vendor-neutral, security-first desktop AI application. **Status: design phase, no code yet.**

### What it is

A desktop AI assistant for people who want to give a language model real work (run commands, manage files, talk to servers) without handing it their credentials or their machine. The model proposes; the app's core decides, acts and records.

### What it is not

- Not a chat window with tools attached directly to the model.
- Not tied to one model vendor: it speaks the OpenAI-compatible API, native Anthropic, and local models through Ollama.
- Not a cloud service: the core, the vault and the audit log run on the user's computer.
- Not a way to run AI-written code on the user's machine: commands run only in separate work environments.
- Not a defense against a computer whose operating system is already fully compromised (root).

### Why it exists

In typical AI desktop apps the model sits too close to tools and credentials, so one prompt injection or one wrong tool call can leak a secret or damage a system. This project moves that trust boundary: the model is treated as untrusted, and everything it can do goes through one checked path.

### Core idea

The model touches nothing directly. It only declares an **intent** ("run this command on that server"). The app's **core** evaluates the intent against rules, forwards it to the right plugin if allowed, filters the result, and only then returns it to the model.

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

### Documents

- Design document: [docs/brainstorm/zero_trust_ai_sandbox.md](docs/brainstorm/zero_trust_ai_sandbox.md) (Turkish): security logic with 11 scenarios, product and architecture decisions (K1–K136+), detailed security measures, roadmap, open decisions (A4–A26).
- Wireframes: [docs/brainstorm/wireframes/](docs/brainstorm/wireframes/) (main window, settings, project settings, vault, audit, memory, review, search, notifications, stats, first-run setup, local windows).

---

## Türkçe

Vendör bağımsız, güvenlik öncelikli masaüstü AI uygulaması. **Durum: tasarım aşaması, henüz kod yok.**

### Nedir

Bir dil modeline gerçek iş (komut çalıştırma, dosya yönetme, sunucularla konuşma) vermek isteyen ama ona kimlik bilgilerini ya da bilgisayarını teslim etmek istemeyen kişiler için masaüstü AI asistanı. Model öneride bulunur; uygulamanın çekirdeği karar verir, eylemi yapar ve kaydeder.

### Ne değildir

- Araçların doğrudan modele bağlandığı bir sohbet penceresi değildir.
- Tek bir model sağlayıcısına bağlı değildir: OpenAI uyumlu API, Anthropic'in kendi API'si ve Ollama üzerinden yerel modellerle konuşur.
- Bulut hizmeti değildir: çekirdek, vault ve denetim logu kullanıcının bilgisayarında çalışır.
- AI'ın yazdığı kodu kullanıcının bilgisayarında çalıştırmanın yolu değildir: komutlar yalnızca ayrı çalışma ortamlarında çalışır.
- İşletim sistemi zaten tamamen ele geçirilmiş (root) bir bilgisayara karşı savunma değildir.

### Neden yapılıyor

Klasik AI masaüstü uygulamalarında model araçlara ve kimlik bilgilerine fazla yakındır; tek bir prompt injection ya da yanlış araç çağrısı bir sırrı sızdırabilir veya sisteme zarar verebilir. Bu proje güven sınırını taşır: model güvenilmez sayılır ve yapabildiği her şey tek bir denetlenen yoldan geçer.

### Temel fikir

Model hiçbir şeye doğrudan dokunmaz; sadece **niyet** bildirir ("şu sunucuda şu komutu çalıştır"). Uygulamanın **çekirdeği (core)** niyeti kurallara göre değerlendirir, uygunsa ilgili plugin'e iletir, sonucu filtreden geçirir ve ancak sonra modele döner.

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

### Dokümanlar

- Tasarım dokümanı: [docs/brainstorm/zero_trust_ai_sandbox.md](docs/brainstorm/zero_trust_ai_sandbox.md): 11 senaryoyla güvenlik mantığı, ürün ve mimari kararları (K1–K136+), ayrıntılı güvenlik önlemleri, yol haritası, açık kararlar (A4–A26).
- Wireframe'ler: [docs/brainstorm/wireframes/](docs/brainstorm/wireframes/) (ana pencere, ayarlar, proje ayarları, vault, denetim, hafıza, inceleme, arama, bildirimler, istatistik, ilk kurulum, yerel pencereler).
