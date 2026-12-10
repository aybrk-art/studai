# AI Orchestrator geliştirme yönergeleri

- Ürün kapsamı ve sağlayıcı koşulları `PROJECT.md` içinde, teslim sırası `ROADMAP.md` içinde yer alır.
- Windows masaüstü giriş noktası `BASLAT.bat` (`src-tauri/target/release/Studai.exe`). Standart test komutu `cargo test --manifest-path src-tauri/Cargo.toml`.
- Sağlayıcı çağrılarında belgelenmiş CLI/SDK protokollerini ve argüman listelerini kullan. Kullanıcı girdisini kabuk komutuna dönüştürme. Kimlik bilgilerini uygulama ayarlarına, görevlere veya günlüklere yazma.
- Sağlayıcı, model ve rol seçimleri kullanıcıya aittir. Eksik CLI, oturum, kota ve sunucu hatalarını görünür tut. Kullanıcı seçimi olmadan ücretli API veya alternatif sağlayıcıya yönlendirme yapma.
- UI denetimi ancak işlevi uygulanmışsa görünür olmalı. Yerel test, gerçek sağlayıcı çağrısı ve hesap/plan doğrulamasını ayrı ayrı belgeleyin.
- Plan ve ajan yanıtlarını veri olarak işleyin. İzin, proje yolu, yürütme politikası ve birleştirme kararı model çıktısından türetilmez.
- Qt pencere işlemlerini ana iş parçacığında yapın. Çalışma başladığında ajan ayarlarının görüntüsünü alın ve arka plan olaylarını Qt sinyalleriyle iletin.
