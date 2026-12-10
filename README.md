# AI Studio

Windows için yerel sohbet ve ajan görevleri. Windows arayüzü Qt WebEngine, yerel HTML/CSS ve Python kullanır. İlk kurulumda `py -3 -m pip install -r requirements.txt` çalıştır.

## Başlat

1. Kullanacağın resmi CLI'ı kur ve kendi terminalinde giriş yap. Codex için `codex login`, Claude Code için `claude auth login`, Antigravity için `agy` komutunu kullan. [Codex CLI](https://learn.chatgpt.com/docs/cli) · [Claude Code](https://code.claude.com/docs/en/quickstart) · [Antigravity](https://antigravity.google/docs/install/)
2. Yeni terminalde CLI'ın `--version` komutunu çalıştır. Windows’ta Orchestrator, bağımsız Codex kurulumunun veya resmi npm paketinin içindeki `codex.exe` dosyasını bulur. Model listesi ve kota için CLI’ın kendi App Server sürecini stdio üzerinden açar. Codex Desktop kapalıyken yerel CLI’ın kayıtlı ChatGPT oturumu kullanılır.
3. `BASLAT.bat` dosyasını aç. **Yönetici** yolundan sağlayıcıyı seç. Antigravity hesabında görünüyorsa Claude Opus’u model listesinden seçebilirsin. Alt ajanları ekle, düzenle, göreve kapat veya sil. Aynı sağlayıcıyla her ajan için ayrı model seçebilirsin. Değişiklikler sonraki sohbet turunda uygulanır.
4. Codex ve Antigravity seçildiğinde ilk model listesi otomatik alınır. **Listeyi yenile** düğmesi listeyi yeniler. Claude Code için model takma adları ve elle giriş sunulur. Model alanını boş bırakırsan CLI varsayılanı kullanılır.
5. Mesajı gönder. Ana model gerektiğinde etkin ajanlara görev verir ve sonuçları bir araya getirir. **Görev akışı** görünümünde canlı durumu, talimatı ve tamamlanan yanıtı incele.

v0.1 tercihleri ilk açılışta okunur. Güncel tercihler ev dizinindeki `.ai-orchestrator-v02.json` dosyasına yazılır. Ajan tanımları için sabit bir sayı sınırı yoktur. Her turda aynı ajana en fazla bir görev verilir ve aynı anda en fazla dört görev çalışır.

## Hesaplar ve kapsam

- **Model sağlayıcıları** penceresi kullanılan CLI sürümünü, Antigravity’nin hesap kota gruplarını, Codex’in ChatGPT kota pencerelerini ve Claude Code’un oturum durumunu gösterir. Windows’ta PATH dışında sağlayıcıların resmi varsayılan CLI konumları da aranır.
- Codex çağrıları ChatGPT oturumu gerektirir ve sunucu plan kotasının dolduğunu bildirirse durur. Antigravity çağrıları kişisel plan kotasını doğrular ve oturum için AI kredisine geçişi kapatır. Claude Code, desteklenen Claude aboneliğiyle oturum açılana kadar yeni varsayılan ayarlarda kapalıdır. Sağlayıcılar arasında otomatik geçiş yapılmaz. [Sağlayıcı koşulları ve mimari](PROJECT.md)
- Sohbet ve danışma görevleri geçici klasörlerde çalışır. Antigravity yönetici seçildiğinde resmi Antigravity ajanı, yalnızca bu tur için açılan yerel MCP aracıyla görev dağıtır. Seçtiğin UTF-8 metin dosyaları sohbet bağlamına eklenir. Git değişikliklerini inceleyebilirsin. Worktree ve değişiklik onayı yol haritasındadır. [Yol haritası](ROADMAP.md)
- Sohbetler, eklenen dosya metinleri ve görev olayları yerel olarak `%LOCALAPPDATA%/AI Studio/workspace.sqlite3` içinde saklanır. Kullanıcı mesajı, görev için seçilen sağlayıcılara gönderilir ve ajan yanıtları ana sağlayıcıya aktarılır.

## Doğrulama

`python -m unittest -v` ile yerel testler çalıştırılır. Antigravity CLI 1.5.28 üzerinden Claude Opus 5.5 Low yöneticisi, Codex GPT-6.2 Sol ve Antigravity Claude Sonnet 5.5 Low ajanlarına aynı turda paralel görev verdi. Diğer Opus ve Sonnet varyantları hesap kataloğunda listelendi. Bağımsız Claude Code 2.1.341 için ücretli oturum olmadığından model çağrısı yapılmadı.
