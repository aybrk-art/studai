# AI Orchestrator

AI Orchestrator, mevcut sağlayıcı oturumlarıyla çalışan yerel bir Windows masaüstü uygulamasıdır. Kullanıcı, uygun uzmanlara görev veren ve sonuçları bir araya getiren tek bir ana ajanla sohbet eder. Ajanın sağlayıcısı, modeli ve rolü uygulama tercihlerinden yönetilir. Oturum açma sağlayıcının resmi aracında tamamlanır.

## v0.1 incelemesi

`app.py` Tkinter arayüzünü ve ev dizinindeki JSON tercihlerini yönetiyor. `engine.py` yerel CLI çağrılarını, yönetici planını ve sonuç birleştirmeyi yürütüyor. `BASLAT.bat` Windows giriş noktası. Beş birim testi başlangıçta geçti ve sağlayıcı çağrıları testlerde taklit ediliyor. İncelenen klasörde Git deposu bulunmadığı için bu klasörde worktree oluşturulamıyor.

Dört sabit rol, sırayla çalışma, geçici boş çalışma dizini ve RAM’de tutulan sohbet geçmişi v0.1’in sınırları. İzin profilleri, proje seçimi, worktree/diff akışı, görev kayıtları, gerçek hesaplarla kabul testi ve Windows paketi eksik. Antigravity için katalog çağrısı mevcut. Codex ve Claude için model kimliği elle seçiliyor.

## Sağlayıcı erişimi

| Sağlayıcı | Resmi entegrasyon | Abonelik ve maliyet sınırı |
| --- | --- | --- |
| OpenAI Codex | `codex login`, `codex exec` ve özel istemciler için JSONL App Server. CLI ve App Server, yerel oturumu kullanır. App Server `model/list` sağlar. | Uygun ChatGPT hesabı yerel CLI oturumunda kullanılabilir. API anahtarıyla oturum ayrı faturalandırma yoludur. Bu makinede `codex login status` ChatGPT oturumunu doğruladı. |
| Google Antigravity | Resmi `agy` tarayıcı girişi, `agy models`, `/usage`, headless CLI ve workspace MCP yapılandırması. | Kişisel Google hesabı resmi Antigravity yürütücüsünde kullanılır. v0.3’te ana ajan, seçili modeli bu yürütücüde çalıştırır ve uzmanlara MCP aracıyla görev verir. Google AI Ultra’nın katılımcı üçüncü taraf uygulamalardaki Gemini erişimi ayrı bir entegrasyondur. |
| Claude Code | Kullanıcı resmi `claude auth login` akışında giriş yapabilir. `claude -p` ve Agent SDK programatik yüzeylerdir. | Anthropic, kullanıcının değiştirilmemiş Claude Code ikilisine kendi aboneliğiyle giriş yapmasına izin veriyor. Ürünlerde ikiliyi çalıştırma ticari koşullara tabi. Uygulamaya Claude.ai girişi ekleme ve tüketici kimlik bilgileriyle kullanıcı adına istek yönlendirme kısıtlı. Genel dağıtım ve Agent SDK için abonelik kullanımı ayrıca doğrulanmalı. Desteklenen ürün entegrasyonu için API/Cloud kimlik doğrulaması ayrı faturalandırılabilir. |

Kaynaklar 10 Aralık 2026 tarihinde incelendi. [Codex kimlik doğrulama](https://learn.chatgpt.com/docs/auth) · [Codex headless](https://learn.chatgpt.com/docs/non-interactive-mode) · [Codex App Server](https://learn.chatgpt.com/docs/app-server) · [Codex SDK](https://learn.chatgpt.com/docs/codex-sdk) · [Antigravity kimlik doğrulama](https://antigravity.google/docs/install/) · [Antigravity kullanım koşulları SSS](https://antigravity.google/docs/faq/) · [Claude Code koşulları](https://code.claude.com/docs/en/legal-and-compliance) · [Claude Code CLI](https://code.claude.com/docs/en/cli-reference)

## OpenCode ve Claw Orchestrator

**OpenCode** model kataloğu, ChatGPT bağlantısı ve kullanıcının yerel Claude Code ikilisini başlatan Claude Agent sağlayıcısını belgeliyor. TypeScript SDK oturum, olay akışı ve worktree API’leri sunuyor. OpenCode kendi entegrasyonunu tarif ediyor. AI Orchestrator için sağlayıcı koşulları ayrıca değerlendirildi. İlk sürüm doğrudan yerel CLI’ları çağırarak ek bir çalışma zamanı gereksinimini önlüyor. [Sağlayıcılar](https://opencode.ai/docs/providers/) · [SDK](https://opencode.ai/docs/build/sdk/)

**Claw Orchestrator** çoklu motor oturumları, paralel dağıtım, oturum devri, ACP ve bağımsız doğrulama yaklaşımı için referans. CLI bayraklarını güncel sürümler ve canlı çağrılarla denetleyen araçları var. Çalışma zamanı olarak değerlendirmek için yerel Windows kurulumu ve sağlayıcı koşulları ayrıca doğrulanmalı. [Claw Orchestrator deposu](https://github.com/Enderfga/claw-orchestrator/)

## Mimari

- Qt WebEngine yerel HTML, CSS, ikon ve yazı tiplerini yükler. QWebChannel köprüsü Python sağlayıcılarını arayüze bağlar. Arka plan görevleri Qt sinyalleriyle arayüzü günceller.
- Orkestrasyon katmanı görevleri ajan kimliğiyle eşler ve sınırlı sayıda eşzamanlı çağrı açar. Claude Code ve Codex yönetici seçildiğinde yapılandırılmış plan kullanılır. Antigravity yönetici seçildiğinde yerel Antigravity ajanı bir MCP araç çağrısıyla görevleri delege eder ve sonuçları kendi oturumunda alır. [Antigravity CLI MCP](https://antigravity.google/docs/mcp/) · [Antigravity kullanım koşulları SSS](https://antigravity.google/docs/faq/)
- Sağlayıcı katmanı resmi CLI’ları yerel alt süreç olarak çağırır. Windows’ta Codex için bağımsız ikili kullanılır. Model ve kota sorguları CLI tarafından başlatılan yeni bir stdio App Server oturumundan gelir. Giriş ve anahtar yönetimi sağlayıcıya aittir. Uygulama sağlayıcılar arasında otomatik olarak geçiş yapmaz ve OAuth verisi toplamaz.
- Gelecekte proje katmanı Git kökünü ve başlangıç commit’ini sabitleyecek, yazabilen görevleri worktree’lere yerleştirecek ve birleştirme öncesi diff ile çakışma adaylarını gösterecek. İzin kararları uygulama kodu ve sağlayıcı politikasıyla uygulanacak.
- SQLite sohbetleri, seçilen proje yollarını, mesajlarla gönderilen dosya metinlerini ve görev olaylarını yerel kullanıcı profilinde saklar. Sağlayıcıların kendi oturum bilgilerini resmi CLI’ları yönetir.
