# Social Workbench

**Görünürlük, AI Arama (GEO), Teknik SEO, Sosyal Kart, Dönüşüm (CRO) ve Rakip Kıyaslama Masaüstü Stüdyosu.**

**Social Workbench**, Royhult Workbench üçlüsünün (Security Workbench · Code Workbench · Social Workbench) büyüme, keşfedilebilirlik ve dijital dönüşüm ayağıdır. Herhangi bir API anahtarına ihtiyaç duymadan gerçek canlı HTTP, HTML, Schema.org JSON-LD, `/robots.txt`, `/sitemap.xml`, `/llms.txt`, indirilen kapak görseli (`og:image`) ve yerel medya/metin analizlerini Rust hızında çalıştırır.

## 8 Büyüme Alanı ve 10 Modül

| Modül | Alan | Ne Ölçer / Ne Üretir? |
|---|---|---|
| **Özet** | Tümü | 0–100 Görünürlük Puanı, Kesin Sorun / İnceleme Radarı dağılımı, canlı site TTFB izleme, Teknik İngilizce **AI İnceleme Dosyası (EN)** ve HTML/MD/JSON/SARIF raporları |
| **Büyüme Haritası** | 8 Alan | 57 deterministik kural kataloğu, elle doğrulama kontrol listesi ve tek tıkla **Tam Görünürlük Denetimi** |
| **AI Arama & GEO** | `GEO` | ChatGPT (`OAI-SearchBot`/`GPTBot`), Perplexity, Gemini, Claude tarayıcı erişimi, `/llms.txt`, Schema.org JSON-LD, `sameAs`, SSR kelime yoğunluğu ve SSS sinyalleri |
| **Teknik SEO & Hız** | `SEO`, `SPD` | Title/Meta uzunluğu, H1, `noindex` alarmı, canonical, robots, sitemap, viewport, görsel alt/WebP, TTFB gecikmesi, Brotli/Gzip sıkıştırma ve render-blocking betikler |
| **Sosyal Kartlar** | `SOC` | Gerçek `og:image` dosyasını indirip piksel/oran/KB (**WhatsApp 300 KB sınırı**) ölçer ve **6 platformda (WhatsApp, X, LinkedIn, Telegram, Facebook, Reddit)** canlı önizleme çizer |
| **Satış & Piksel (CRO)** | `CRO`, `TRK` | CTA düğmeleri, tek tıkla WhatsApp (`wa.me`), telefon/e-posta/form, sosyal kanal bağlantıları, güven/fiyat sinyalleri, GA4/Plausible/Cloudflare ve çift piksel tespiti |
| **Medya & Kanca Lab** | `MED` | Yerel PNG/JPG/WebP için TikTok/Reels/Shorts **9:16 Safe-Zone**, **YouTube 168×94 mobil okunabilirlik**, kontrast ölçümü + 7 platformluk **Kanca & Mobil Katlama Simülatörü** |
| **Rakip Kıyas & Teklif** | `CMP` | Hedef siteyi 1–3 rakiple eşzamanlı kıyaslar ve tek tıkla sunuma hazır **Müşteri Teklif Raporu (HTML)** üretir |
| **Platform Rehberi** | 10 Platform | YouTube, Instagram, TikTok, WhatsApp, Facebook, Telegram, X, LinkedIn, Reddit ve Google/AI Arama için güncel algoritma sinyalleri ve AI dağıtım promptları |
| **AI & MCP Köprüsü** | MCP / CLI | `SocialWorkbench.exe mcp` (5 yerel MCP aracı) ve `SocialWorkbench.exe tara <url>` CLI köprüsü |

## CLI & MCP Kullanımı

```bash
# Tam canlı site denetimi ve Teknik İngilizce AI İnceleme Dosyası
SocialWorkbench.exe tara https://yalnizkodlamaci.com --ai-dossier rapor.md

# Antigravity / Claude Code / Cursor için yerel MCP sunucusu
SocialWorkbench.exe mcp
```

## Kurulum & Güncelleme

- Resmî sayfa: https://yalnizkodlamaci.com/social-workbench.html
- Otomatik Ed25519 imzalı güncelleme desteği ve **Royhult Launcher** entegrasyonu dahildir.
