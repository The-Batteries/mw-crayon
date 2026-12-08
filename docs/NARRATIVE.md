# MoonWitness × A-L-L-A-H.com: Narasi CRAYON — COLORING UNIVERSE

> *"In the end, we are all witnesses... We observe with proof. We stay inside the lines. We color the universes."*

![A-L-L-A-H.com Empire of Light Flagship Reference](../assets/references/ref-09-allah-empire-of-light-v1.jpg)

---

## 1. Mengapa Ada CRAYON? (The Witness Who Colors)

Sebagian besar perangkat lunak modern memaksa manusia dan tim bekerja di dalam potongan-potongan terpisah: satu alat untuk orkestrasi AI, satu alat untuk tugas dan backlog, satu alat untuk catatan pengetahuan, satu alat untuk hosting cloud, dan satu alat lagi untuk infrastruktur jaringan atau penagihan. Akibatnya konteks hilang di perbatasan antar alat, bukti kerja terputus, dan tidak ada satu garis konsisten yang mengikat niat hingga eksekusi.

**CRAYON — COLORING UNIVERSE** lahir di persimpangan dua disiplin di dalam ekosistem **A-L-L-A-H.com | Empire of Light**:

1. **MoonWitness (Saksi yang Mengamati):** Epistemologi yang menuntut bukti di setiap batas. Tidak ada klaim tanpa jejak, tidak ada eksekusi agen tanpa otorisasi lease, dan tidak ada perubahan yang lolos tanpa audit trail yang dapat diverifikasi. Bulan sabit adalah lambang pengamat yang sunyi; *proof arc* di sekelilingnya menandakan pengamatan yang terukur.
2. **CRAYON (Alat yang Mewarnai):** Dalam peta *The Nine Worlds* (`ref-08`, `ref-09`, `ref-10`), World 06 adalah **CRAYON — Imagine · Draw · Inspire · Educate · For All Generation**. Di dalam repositori ini, visi tersebut diwujudkan sebagai platform native Rust dengan **12 Coloring Universes** — 12 domain operasional yang berbagi satu kernel, satu model identitas, dan satu bahasa kontrak.

Slogan utamanya: **Observed, then colored. Verified inside the lines.**

---

## 2. Dari ROCKSOUL & SHADOW Command Center ke 12 Universe

Visi visual CRAYON tidak datang dari template generik. Ia tumbuh langsung dari lini cerita **ROCKSOUL ("The Quiet Guy / The Human Pen")**, **SHADOW Command Center**, dan peta **Empire of Light**:

| Pilar Referensi | Elemen yang Diserap ke CRAYON |
|---|---|
| `ref-01` & `ref-02` (`ROCKSOUL Diary`) | Komposisi panel komik cosmic-rooftop, label kuning penegas (`YELLOW HIGHLIGHTER`), tipografi *Thinking 100% / Talking 2%*, narasi pencipta pendiam yang menulis sejarah lewat *Human Pen*. |
| `ref-03` & `ref-05` (`SHADOW Command Center`) | Struktur UI Command Center padat informasi: sidebar bernomor `01..08`, KPI ribbon berenergi tinggi, panel Story Studio, Publishing Flow, Mission Queue, dan Signal Map. |
| `ref-04` (`MoonWitness Landing`) | Palet langit malam + neon magenta/cyan, halftone lunar orb, mahkota 3-pucuk kuning, dan peta konstelasi witness global. |
| `ref-06` & `ref-07` (`A-L-L-A-H War Room`) | Disiplin *99 AI Agents* dan alur operasi 8-tahap berbasis bukti: *Monitor -> Analyze -> Classify -> Respond -> Action -> Educate -> Protect -> Learn*. |
| `ref-08`, `ref-09`, `ref-10` (`Empire of Light`) | Sintesis tertinggi: kaligrafi cahaya di atas kota malam, figur ROCKSOUL DX berjaket 313 menatap cakrawala, dan kartu *The Nine Worlds* tempat World 06 **CRAYON** berdiri sejajar dengan **MOONWITNESS**, **ARSY**, **HUMAN-PEN**, **SIDRA**, **ROCKSOUL DX**, **SIN CAN**, **MYTHOS**, dan **ANGEL WITH SHOTGUN**. |

---

## 3. Arsitektur Narasi: Satu Kernel, Dua Belas Universe

Setiap warna spektral di CRAYON bukan sekadar dekorasi antarmuka — ia adalah **legenda domain** yang menunjukkan di universe mana sebuah aksi tercatat:

- **U01 Core (`crayon-core`, `crayon-orm`) — Cyan `#22D3EE`:** Identitas, sesi, RBAC/ABAC, brankas rahasia AES-256-GCM, audit append-only, dan meta-ORM registry dinamis.
- **U02 AI (`crayon-ai`) — Violet `#8B5CF6`:** Gateway AI terpadu (OpenAI, Anthropic, Gemini) dengan skema kanonik tanpa *silent drop*, pool akun terenkripsi, serta kuota adaptif berbasis *cooldown*.
- **U03 Agent (`crayon-agent`) — Magenta `#EC4899`:** Harness eksekusi agen dengan izin alat berlapis, checkpoint yang dapat diputar ulang, serta organisasi agen (peran, lease eksklusif, heartbeat).
- **U04 Developer (`apps/cli`, `apps/desktop`, `apps/web`) — Amber `#F59E0B`:** Command Center web punk-zine (`React + Vite + Tailwind + shadcn/ui`), CLI native, dan antarmuka IDE/terminal terintegrasi.
- **U05 Automation (`crayon-workflow`) — Emerald `#10B981`:** Mesin workflow DAG deterministik dengan simpul yang dapat dilanjutkan ulang (*durable resume*) dan jejak eksekusi per langkah.
- **U06 Work (`crayon-work`) — Cyan `#22D3EE`:** Manajemen proyek, work item, graf dependensi asiklik, dan penugasan lintas manusia maupun agen.
- **U07 Knowledge (`crayon-knowledge`) — Violet `#8B5CF6`:** Vault Markdown dengan identitas dokumen persisten, pengindeksan teks & gerbang retrieval terstruktur.
- **U08 Cloud (`crayon-cloud`) — Magenta `#EC4899`:** Orkestrasi deployment, registri domain/TLS, dan host agent terkelola dengan verifikasi identitas SSH.
- **U09 Network (`crayon-network`) — Amber `#F59E0B`:** Server RADIUS native (RFC 2865/2866 + RFC 9765 TLS/RadSec), profil vendor VSA, akuntansi sesi ISP, dan koordinasi mesh VPN.
- **U10 Business (`crayon-business`) — Emerald `#10B981`:** Buku besar penagihan multi-mata uang (*immutable ledger*), langganan, faktur, dan kepatuhan kuota layanan.
- **U11 Growth (`crayon-business` / growth module) — Magenta `#EC4899`:** Mesin konten terstruktur dan sistem *outreach* terkendali dengan batas laju serta otorisasi eksplisit.
- **U12 Observability (`crayon-observability`) — Cyan `#22D3EE`:** Telemetri terpadu (log, metrik, trace) dengan redaksi PII/rahasia otomatis pada titik pengumpulan.

---

## 4. Kontrak Eksekusi & Pembuktian

CRAYON dirancang dengan empat prinsip operasional yang mengikat kode maupun antarmuka:

1. **Rust-First Single Runtime:** Backend inti ditulis dalam **Rust 2024 Edition (`rustc 1.100.1`)** dengan **Axum 0.8 + Tokio** sehingga dapat berjalan sebagai biner mandiri di lingkungan lokal maupun VPS tanpa runtime pihak kedua.
2. **Design-Time vs Runtime Separation:** Meta-ORM (`crayon-orm`), definisi workflow (`crayon-workflow`), dan antrean pekerjaan (`crayon-work`) memisahkan skema rancangan dari state eksekusi agar mutasi tetap tervalidasi.
3. **Fail-Closed Security & Evidence:** Rahasia terenkripsi AES-256-GCM + zeroization, akses ditolak secara default tanpa lease/policy aktif, dan klaim penyelesaian diverifikasi melalui `.brain/master_task.json` beserta `.brain/audit/` dan TaskOS proof.
4. **Identitas Visual Konsisten:** Spesifikasi penuh palet `#09090B` / `#E2E8F0` / lima tinta spektral, anatomi logo, aturan *clearspace*, 12 ikon universe, serta kontrak tipografi terdokumentasi di [`assets/BRAND_DNA.md`](../assets/BRAND_DNA.md).
