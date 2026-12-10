# Yol haritası

## v0.2 · Yerel sohbet ve görev yürütme

- Sağlayıcısı, modeli ve rolü değiştirilebilir ajan listesi. v0.1 tercihlerinin okunması.
- Ana modelden yapılandırılmış görev seçimi, sınırlı eşzamanlı yürütme, canlı görev durumları ve tamamlanan ajan mesajları.
- Belgelenmiş yerel CLI çağrıları, mümkün olan otomatik model keşfi ve Windows’ta doğrulanabilen yüzeylerin çalıştırılması.

## Sonraki teslim · Sağlayıcı oturumları

- v0.3’te Antigravity yöneticiliği, canlı Claude Opus ve Sonnet çağrıları, Codex ile paralel görev ve iki sağlayıcının kota ekranı tamamlandı.
- v0.3.1 Windows’ta bağımsız Codex CLI 0.175.0 ile çalışır. Model ve kota sorguları için kendi CLI alt sürecini açar. Bağlantı ekranı kullanılan sürümü gösterir.
- Doğrudan Claude Code’u desteklenen bir kullanıcı aboneliğiyle Windows’ta uçtan uca doğrula. Claude dağıtım koşullarını ve Claude Agent model listesi için resmi arayüzü doğrula.
- Codex App Server ve Antigravity ACP üzerinden oturum sürdürmeyi, iptali, sağlayıcı olay akışını ve izin isteklerini bağla.
- AI Studio masaüstü arayüzünde sohbetler, görev geçmişi ve proje listesi SQLite üzerinden yeniden yüklenir. Uzun geçmişler için sayfalama ve arama performansı sonraki aşamadadır.

## Sonraki teslim · Proje ve Git worktree

- Proje kökünü ve başlangıç commit’ini seç, kirli çalışma ağacını görünür kıl. Her yazabilen göreve ayrı worktree ve dal ayır.
- Sağlayıcı yeteneklerini bağımsız ajan izinlerine eşle. Desteklenmeyen izin kombinasyonlarını göster ve görevi başlatma.
- Değişen dosyaları karşılaştır, kesişimleri ve Git birleştirme uyuşmazlıklarını göster. Kullanıcının onayıyla tek tek uygula. Başarısız görevlerin worktree’lerini inceleme için sakla.

## Sonraki teslim · Windows dağıtımı

- Koyu tema ve klavye erişimini iyileştir. Uzun sohbetler, çok sayıda ajan ve görev ayrıntıları için kullanılabilirlik testi yap.
- Windows paketini oluştur. Temiz makinede kurulum, hesap geçişi, çevrimdışı hata, paralel görev ve worktree senaryolarını sınayıp doğrulanmış sağlayıcı sürümlerini yayımla.
