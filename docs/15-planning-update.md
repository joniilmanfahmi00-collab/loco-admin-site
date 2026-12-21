# Realtime Engine Architecture Planning

**Status:** Proposed / Planning  
**Implementation:** Rust  
**Primary Use Case:** Real-time communication, event delivery, connection management, and recovery  
**Initial Integration Target:** Loco Admin  
**Architecture Style:** Modular engine with pluggable adapters

## 1. Overview

Realtime Engine direncanakeun minangka engine komunikasi realtime berbasis Rust anu ngadukung Server-Sent Events (SSE) jeung WebSocket.

Tujuan utamana nyaéta nyayogikeun infrastruktur realtime anu ringan, terukur, jeung bisa dikontrol sacara eksplisit. Engine ieu henteu saukur ngurus pangiriman event, tapi ogé connection lifecycle, subscription, event retention, reconnection, resource protection, jeung observability.

Engine dirancang minangka komponén mandiri. Loco Admin bisa ngagunakeunana ngaliwatan integration adapter tanpa kudu ngandung sakabéh implementasi realtime di jero framework admin.

Ngaran kerja pikeun engine utama nyaéta **Comms**. Ngaran subsystem diideuan ku istilah komunikasi jeung mékanika tactical game, kaasup Call of Duty: Warzone. Ieu ngan saukur inspirasi penamaan internal, lain bagian tina produk resmi atawa afiliasi jeung game éta.

## 2. Design Principles

Perancangan engine kudu nuturkeun prinsip ieu:

1. **Resource-conscious:** Unggal koneksi, queue, cache, jeung background task kudu boga resource limit anu jelas.
2. **Bounded by default:** Hindarkeun unbounded channel, unbounded buffer, jeung state anu tumuwuh tanpa wates.
3. **Transport flexibility:** SSE jeung WebSocket miboga adapter jeung lifecycle anu saluyu jeung karakter masing-masing.
4. **Explicit configuration:** Timeout, heartbeat, retention, retry, rate limit, jeung concurrency kudu bisa dikonfigurasi.
5. **Recoverable connections:** Koneksi anu pegat kudu bisa nyambung deui kalayan mékanisme recovery anu jelas.
6. **Observable:** Engine kudu nyadiakeun metrics jeung tracing pikeun ngukur kaayaan operasional.
7. **Distributed-ready:** Bisa dimimitian ku in-memory backend, tuluy ngagunakeun Redis lamun deployment merlukeun koordinasi antar-instance.
8. **Framework-independent core:** Core engine henteu meunang gumantung langsung kana Loco Admin.

## 3. Planned Subsystems

### 3.1 Comms

**Role:** Main Communication and Transport Engine

Comms mangrupa facade utama anu ngahubungkeun sakabéh subsystem realtime.

Tanggung jawab:

- Nyadiakeun interface pikeun SSE jeung WebSocket.
- Ngatur transport adapter.
- Ngatur connection lifecycle.
- Ngirim jeung narima message.
- Ngahubungkeun subscription jeung event delivery.
- Ngatur graceful shutdown.
- Nyadiakeun integration interface pikeun aplikasi host.

Comms henteu kudu nyampur business logic aplikasi kana transport layer.

### 3.2 Tac Map

**Role:** Routing and Subscription Registry

Tac Map ngatur peta komunikasi antara publisher, subscriber, topic, jeung channel.

Tanggung jawab:

- Topic jeung channel registration.
- Subscribe jeung unsubscribe.
- Event routing.
- Connection-to-channel mapping.
- Channel access checking.
- Multi-instance routing integration.

Contona, aplikasi bisa ngabogaan channel:

- `dashboard.transactions`
- `dashboard.notifications`
- `users.{id}.activity`
- `reports.{id}.status`

Subscription kudu diverifikasi ku server. Client henteu meunang otomatis ngaksés channel ngan ku cara nyaho ngaran topic-na.

### 3.3 Ping

**Role:** Heartbeat and Connection Health

Ping ngatur deteksi koneksi anu masih aktif, idle, atawa geus teu valid.

Tanggung jawab:

- Heartbeat scheduling.
- Ping/pong handling pikeun WebSocket.
- SSE connection liveness management.
- Idle connection detection.
- Stale connection cleanup.
- Connection health metrics.

Heartbeat interval jeung timeout kudu bisa dikonfigurasi.

Implementasi ogé kudu merhatikeun proxy, load balancer, jeung jaringan anu bisa nutup koneksi idle.

### 3.4 Safe Zone

**Role:** Runtime Protection and Resource Management

Safe Zone ngajaga engine tina konsumsi resource anu kaleuleuwihi jeung traffic anu henteu normal.

Tanggung jawab:

- Bounded concurrency.
- Connection limits.
- Per-client jeung per-endpoint rate limiting.
- Message size limits.
- Outbound queue limits.
- Backpressure.
- Request jeung connection timeout.
- Slow-consumer handling.
- Graceful degradation.
- Circuit breaker lamun diperlukeun.

Safe Zone ogé jadi tempat integrasi Runtime Rate Limiter.

Rate limiting wajib dievaluasi di sisi server. Browser-side throttle jeung debounce ngan dipaké pikeun ngurangan request anu teu perlu, lain minangka kaamanan utama.

Pikeun deployment multi-instance, Redis bisa dipaké minangka shared state backend pikeun distributed rate limiting.

### 3.5 Recon

**Role:** Observability and Diagnostics

Recon nyadiakeun gambaran operasional ngeunaan kaayaan realtime engine.

Tanggung jawab:

- Active connection metrics.
- Connection lifecycle metrics.
- Reconnect count.
- Event delivery count.
- Message throughput.
- Queue depth.
- Dropped event count.
- Rate-limit statistics.
- CPU jeung memory observation.
- Latency measurement.
- Error jeung timeout tracking.
- Distributed tracing integration.

Metrics kudu bisa dipaké pikeun nangtukeun bottleneck, memory growth, slow consumers, jeung masalah koneksi.

Payload anu ngandung data pribadi atawa rahasia henteu meunang diasupkeun kana logs sacara otomatis.

### 3.6 Purgatory

**Role:** Bounded Event Retention and Replay Buffer

Purgatory mangrupa temporary storage pikeun event atawa snapshot anu masih boga nilai pikeun reconnect recovery.

Tanggung jawab:

- Temporary event retention.
- Event sequence identification.
- Replay buffer.
- Snapshot retention.
- TTL-based expiration.
- Size-based eviction.
- Per-topic atawa per-partition retention limits.
- Memory usage accounting.

Purgatory henteu dirancang minangka tempat pikeun nyimpen sakabéh hasil renderan HTML HTMX.

Default behavior nyaéta nyimpen event terstruktur atawa snapshot anu relevan. HTML fragment caching bisa dijadikeun optimasi opsional lamun aya kabutuhan anu jelas.

Unggal retention entry kudu boga wates waktu jeung ukuran. Purgatory henteu otomatis ngajamin durability lamun ngan ngagunakeun in-memory backend.

### 3.7 Resurgence

**Role:** Reconnection and Session Recovery

Resurgence ngatur prosés mulangkeun koneksi sanggeus client pegat atawa transport gagal.

Tanggung jawab:

- Reconnection protocol.
- Session resumption.
- Last Event ID atawa cursor handling.
- Event replay coordination.
- Recovery state management.
- Resume-window validation.
- Full resynchronization fallback.

Resurgence nangtukeun naha client masih bisa neruskeun event delivery tina posisi saméméhna.

Lamun event anu diperlukeun geus dipiceun ku retention policy Purgatory, Resurgence kudu ngalih kana snapshot synchronization.

Pikeun SSE, mékanisme recovery bisa ngamangpaatkeun event identifier jeung Last-Event-ID. Pikeun WebSocket, kudu aya protocol cursor atawa resume token anu dirancang sacara eksplisit.

Resurgence henteu jadi tempat nyimpen event. Purgatory nyimpen data reténsina, sedengkeun Resurgence ngatur prosés recovery-na.

### 3.8 Loadout

**Role:** Configuration and Policy Profiles

Loadout nyadiakeun kumpulan konfigurasi pikeun ngatur karakteristik engine dina deployment anu béda.

Conto konfigurasi:

- Development Profile.
- Production Profile.
- Low Resource Profile.
- High Concurrency Profile.
- SSE Profile.
- WebSocket Profile.

Parameter anu bisa dikonfigurasi:

- Heartbeat interval.
- Connection timeout.
- Maximum connections.
- Message size limit.
- Queue capacity.
- Event retention period.
- Maximum retention size.
- Rate-limit policy.
- Reconnection window.
- Retry behavior.

Loadout ngan ukur nyadiakeun configuration profile. Unggal subsystem tetep boga tanggung jawab pikeun nerapkeun jeung mariksa konfigurasina.

### 3.9 Restock

**Role:** State Snapshot and Synchronization

Restock direncanakeun minangka mekanisme pikeun nyingkronkeun deui state client nalika event replay henteu cukup pikeun mulangkeun kaayaan panganyarna.

Tanggung jawab:

- Snapshot generation interface.
- Snapshot retrieval.
- State resynchronization.
- Version atawa revision checking.
- Snapshot invalidation.
- Recovery fallback integration.

Restock henteu kudu nyadiakeun universal database cache. Data snapshot kudu disadiakeun ku aplikasi host atawa state provider anu boga wewenang kana data éta.

Restock mangrupa subsystem advanced sarta henteu wajib aya dina MVP.

## 4. Subsystem Interaction

Gambaran konseptual:

```text
                  REALTIME ENGINE
                         |
                       COMMS
                         |
                      TAC MAP
                         |
             +-----------+-----------+
             |                       |
            PING                  SAFE ZONE
             |                       |
             +-----------+-----------+
                         |
                    EVENT DELIVERY
                         |
               +---------+---------+
               |                   |
           PURGATORY           RESURGENCE
               |                   |
               +---------+---------+
                         |
                      RESTOCK

       RECON  = Observability Across Subsystems
       LOADOUT = Shared Configuration and Policies
```

Diagram ieu mangrupa gambaran tanggung jawab, lain urutan eksekusi wajib pikeun unggal request.

## 5. Connection and Event Lifecycle

### 5.1 Initial Connection

1. Client nyieun koneksi ka endpoint realtime.
2. Comms nangtukeun transport anu dipaké.
3. Safe Zone mariksa connection limit jeung policy.
4. Authentication jeung authorization dipariksa ku aplikasi host.
5. Tac Map ngadaptarkeun subscription anu diidinan.
6. Ping ngamimitian monitoring connection health.
7. Event delivery siap ngirimkeun data.

### 5.2 Event Delivery

1. Aplikasi host publish event.
2. Tac Map nangtukeun subscriber anu relevan.
3. Safe Zone mariksa kapasitas jeung queue limits.
4. Comms ngirim event ngaliwatan transport anu dipilih.
5. Recon ngarekam métrik delivery.
6. Purgatory sacara opsional nahan event pikeun retention jeung recovery.

### 5.3 Disconnected Client

1. Connection termination dideteksi.
2. Tac Map ngabersihan subscription anu geus teu valid.
3. Ping ngeureunkeun heartbeat.
4. Resurgence nangtukeun eligibility pikeun resume.
5. Event anu masih aya dina retention window bisa dipaké deui.

### 5.4 Reconnection

1. Client nyambung deui.
2. Resurgence mariksa cursor atawa Last Event ID.
3. Purgatory nyadiakeun event anu masih aya.
4. Event anu kaliwat dikirim deui lamun replay masih valid.
5. Lamun replay window geus kaliwat, Restock bisa nyadiakeun snapshot panganyarna.
6. Comms neruskeun event delivery normal.

## 6. Storage and Redis Integration

Engine kudu bisa jalan tanpa Redis pikeun deployment single-instance.

Backend storage anu direncanakeun:

**In-Memory Backend**

- Pikeun development jeung single-instance deployment.
- Latency handap.
- Teu merlukeun external infrastructure.
- State henteu otomatis dibagikeun antar-instance.
- Data volatile nalika process eureun.

**Redis Backend**

- Shared rate-limit counters.
- Distributed quarantine state lamun engké diperlukeun.
- Shared coordination antar-instance.
- Temporary event retention lamun backend Purgatory ngadukungna.
- TTL-based expiration.
- Atomic state operations.

Redis henteu kudu dipaké pikeun unggal event atawa unggal WebSocket message. Local fast-path bisa dipaké pikeun ngurangan round trip, sedengkeun Redis dipaké pikeun koordinasi anu memang merlukeun shared state.

Redis outage policy kudu bisa dikonfigurasi dumasar kana kategori operasi. Contona, login protection bisa merlukeun fail-closed, sedengkeun fitur telemetry non-kritis bisa ngagunakeun fail-open. Ulah maké hiji policy pikeun sakabéh subsystem.

Redis ogé henteu otomatis ngajamin durability. Kabutuhan persistence jeung recovery kudu ditangtukeun sacara misah.

## 7. Browser Interaction Management

Browser-side interaction guard kudu dipisahkeun tina server-side rate limiter.

Pikeun integrasi HTMX jeung Alpine.js, client-side behavior bisa ngawengku:

- Debounce pikeun search.
- Throttle pikeun event input anu sering robah.
- Duplicate submission prevention.
- Request cancellation.
- Polling interval management.
- Pause polling nalika tab henteu aktif.
- Reconnection backoff.
- Cleanup timer jeung event listener.

Kontrol ieu tujuanana pikeun ngurangan request anu teu perlu jeung ngajaga UX.

Sanajan client geus ngagunakeun throttle atawa debounce, server tetep wajib mariksa request jeung menerapkan rate limit.

## 8. Security Requirements

Security kudu jadi bagian tina desain awal, lain tambahan sanggeus engine réngsé.

Kabutuhan utama:

- Server-side authentication.
- Channel jeung topic authorization.
- Per-client connection limit.
- Per-user atawa per-IP rate limiting kalayan konteks anu leres.
- Message size validation.
- Payload validation.
- Connection timeout.
- Protection tina subscription unauthorized.
- Safe error responses.
- CSRF protection pikeun HTTP endpoints anu ngagunakeun cookie authentication.
- Origin validation pikeun WebSocket lamun saluyu jeung authentication model.
- Sanitization sarta escaping di sisi aplikasi nalika HTML di-render.
- No arbitrary execution tina payload client.
- No sensitive payload logging by default.

IP address henteu meunang dijadikeun hiji-hijina identitas pikeun nangtukeun abuse. Session, authenticated user, endpoint, jeung pola request bisa jadi faktor tambahan.

## 9. Performance and Reliability Requirements

Engine kudu diuji dina workload anu ngagambarkeun pamakéan nyata.

Métrik anu kudu dipantau:

- Active connections.
- Connection establishment latency.
- Event delivery latency.
- Throughput.
- p50, p95, jeung p99 latency.
- CPU utilization.
- RSS memory.
- Allocation behavior lamun bisa diukur.
- Outbound queue depth.
- Dropped events.
- Reconnect success rate.
- Redis operation latency.
- Timeout jeung error rate.

Test scenario:

1. Single-client connection.
2. Multiple concurrent SSE clients.
3. Multiple concurrent WebSocket clients.
4. High-frequency event delivery.
5. Slow consumer.
6. Unstable network jeung reconnect.
7. Event replay jeung snapshot recovery.
8. Rate-limit enforcement.
9. Redis unavailable.
10. Graceful shutdown.
11. Long-running soak test.

Target angka kinerja kudu ditangtukeun sanggeus baseline benchmark, lain dijieun dumasar kana perkiraan.

Engine kudu boga bounded queues jeung backpressure. Nalika client henteu sanggup narima event dina kapasitas anu ditangtukeun, engine kudu bisa nerapkeun strategi anu jelas: coalescing, dropping event anu geus teu relevan, atawa termination pikeun koneksi anu terus-terusan ngalanggar limit.

## 10. Development Roadmap

### Phase 0: Research and Architecture Validation

- Nangtukeun runtime jeung async ecosystem.
- Validasi pilihan transport SSE jeung WebSocket.
- Nangtukeun connection lifecycle.
- Nangtukeun event protocol.
- Nangtukeun storage abstraction.
- Nangtukeun resource budget.
- Nyieun architecture decision records.

### Phase 1: Core Foundation

- Comms facade.
- Basic connection management.
- SSE transport.
- WebSocket transport.
- Tac Map.
- Ping.
- Loadout configuration.

### Phase 2: Runtime Protection

- Safe Zone.
- Bounded concurrency.
- Connection limits.
- Rate limiting.
- Message size limits.
- Backpressure.
- Slow-consumer handling.

### Phase 3: Observability

- Recon.
- Metrics.
- Tracing.
- Connection diagnostics.
- Queue monitoring.
- Memory observation.

### Phase 4: Recovery

- Purgatory.
- Event retention.
- Event sequence ID.
- Resurgence.
- Reconnection protocol.
- Replay window.

### Phase 5: Distributed Support

- Redis adapter.
- Distributed rate limiting.
- Multi-instance coordination.
- Shared subscription routing lamun diperlukeun.
- Redis failure handling.

### Phase 6: Advanced Synchronization

- Restock.
- Snapshot synchronization.
- Version checking.
- State recovery.
- Advanced recovery policy.

### Phase 7: Framework Integration

- Loco Admin integration adapter.
- HTMX integration examples.
- Alpine.js client integration.
- Documentation.
- Example applications.
- Integration benchmark.

## 11. MVP Scope

MVP henteu kudu langsung ngawengku sakabéh subsystem.

Fokus awal nyaéta:

- Comms.
- SSE jeung WebSocket transport dasar.
- Tac Map.
- Ping.
- Safe Zone.
- Basic Recon.
- Loadout.

Purgatory jeung Resurgence bisa diasupkeun sanggeus event protocol jeung connection lifecycle geus stabil.

Redis, Restock, jeung fitur distributed advanced bisa ditambahkeun sanggeus aya kabutuhan nyata.

## 12. Non-Goals

Realtime Engine henteu direncanakeun pikeun:

- Ngagantikeun database aplikasi.
- Ngagantikeun message broker durable.
- Ngatur business logic aplikasi.
- Ngagantikeun authentication system aplikasi host.
- Ngajamin sakabéh event pasti nepi ka client.
- Nyimpen sakabéh HTML rendering hasil request.
- Nyadiakeun unbounded event history.
- Maksa unggal deployment ngagunakeun Redis.
- Nyadiakeun universal ORM atawa database abstraction.

Sagala durability guarantee kudu dijelaskeun dumasar kana backend anu dipaké.

## 13. Initial Architecture Decisions to Validate

Saméméh implementasi API distabilkeun, sababaraha kaputusan kudu divalidasi:

1. Runtime jeung async ecosystem anu bakal dipaké.
2. Transport abstraction pikeun SSE jeung WebSocket.
3. Event envelope jeung serialization format.
4. Topic naming jeung subscription authorization.
5. Connection identity jeung session lifecycle.
6. Event ordering jeung replay semantics.
7. Purgatory retention strategy.
8. Redis data model jeung atomic operations.
9. Backpressure jeung slow-consumer policy.
10. Observability interface.
11. Error handling jeung shutdown behavior.
12. Integration contract jeung Loco Admin.

## 14. Guiding Principle

Realtime Engine kudu dirancang pikeun ngatur komunikasi jeung resource sacara eksplisit.

Tujuanana lain ngan bisa ngajaga rébuan koneksi atawa ngahasilkeun throughput anu luhur, tapi ogé bisa ngajaga stabilitas nalika client lambat, koneksi henteu stabil, event datang kaleuleuwihi, atawa salah sahiji dependency keur gagal.

Unggal subsystem kudu boga tanggung jawab anu écés, resource budget anu bisa diukur, sarta kontrak integrasi anu bisa diuji.

**Comms should make real-time communication manageable, recoverable, observable, and resource-conscious.**