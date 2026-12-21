# Rich Text Editor Architecture

- **Project:** Loco Admin
- **Status:** Accepted (phases 1-3 implemented; see ADR 0026)
- **Category:** Frontend Architecture / Form Components / Security
- **Target Stack:** Loco.rs, SeaORM, HTMX, Alpine.js, Tailwind CSS
- **Editor Proposal:** Tiptap / ProseMirror
- **HTML Sanitizer Proposal:** Ammonia
- **Rendering Strategy:** Server-rendered HTML with progressive enhancement

---

## 1. Overview

Loco Admin membutuhkan Rich Text Editor sebagai salah satu komponen resmi Form Builder untuk mendukung pengelolaan konten terformat seperti artikel, deskripsi, dokumentasi, dan informasi administratif.

Implementasi harus mengikuti prinsip arsitektur Loco Admin:

- Loco-first integration.
- Server-rendered architecture.
- Progressive enhancement.
- Explicit configuration.
- Secure by default.
- Bounded resource consumption.
- Framework-independent frontend component lifecycle.

Rich Text Editor tidak boleh mengubah Loco Admin menjadi aplikasi SPA atau memperkenalkan ketergantungan terhadap framework frontend tertentu.

Editor bertanggung jawab terhadap pengalaman penulisan, sedangkan server bertanggung jawab terhadap validasi, sanitasi, otorisasi, dan penyimpanan konten.

### 1.1 Objectives

1. Menyediakan editor WYSIWYG yang dapat digunakan melalui Form Builder.
2. Mendukung integrasi dengan HTMX dan Alpine.js.
3. Menghasilkan HTML dengan struktur yang konsisten.
4. Menyediakan server-side HTML sanitization berbasis allowlist.
5. Mencegah penyimpanan konten HTML berbahaya.
6. Memastikan lifecycle editor aman ketika elemen DOM diganti oleh HTMX.
7. Menyediakan konfigurasi toolbar dan fitur secara eksplisit.
8. Meminimalkan ketergantungan frontend yang tidak diperlukan.

### 1.2 Non-Goals

Implementasi awal tidak bertujuan menyediakan:

- Full document editor seperti Microsoft Word.
- Collaborative editing secara realtime.
- Arbitrary HTML editing.
- Arbitrary JavaScript execution.
- Arbitrary CSS styling.
- General-purpose page builder.
- Embedded third-party applications.
- Automatic support untuk seluruh extension editor.

Fitur lanjutan dapat dipertimbangkan setelah core editor stabil.

---

## 2. Architecture Overview

Rich Text Editor terdiri dari dua subsystem utama:

1. Frontend Editor.
2. Backend HTML Sanitizer.

Keduanya memiliki tanggung jawab berbeda dan tidak boleh saling menggantikan.

```text
┌─────────────────────────────────────────────┐
│                Loco Admin                   │
│                                             │
│  ┌───────────────────────────────────────┐  │
│  │             Form Builder              │  │
│  │                                       │  │
│  │  RichText::new("content")             │  │
│  └───────────────────┬───────────────────┘  │
│                      │                      │
│                      ▼                      │
│  ┌───────────────────────────────────────┐  │
│  │           Frontend Editor             │  │
│  │                                       │  │
│  │  JavaScript Editor                    │  │
│  │  Toolbar                              │  │
│  │  Editor Schema                        │  │
│  │  Form Synchronization                 │  │
│  └───────────────────┬───────────────────┘  │
│                      │                      │
│                      ▼                      │
│              HTML Form Input                │
│                      │                      │
└──────────────────────┼──────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────┐
│                Loco Server                  │
│                                             │
│  Request Parsing                            │
│       │                                     │
│       ▼                                     │
│  Input Validation                           │
│       │                                     │
│       ▼                                     │
│  Authorization                              │
│       │                                     │
│       ▼                                     │
│  HTML Sanitizer                             │
│       │                                     │
│       ▼                                     │
│  Persistence                                │
│       │                                     │
│       ▼                                     │
│  SeaORM / Database                          │
└─────────────────────────────────────────────┘
```

### 2.1 Frontend Responsibilities

Frontend editor bertanggung jawab terhadap:

- Text editing.
- Toolbar interactions.
- Keyboard shortcuts.
- Editor schema.
- Local editing state.
- Form value synchronization.
- Editor initialization.
- Editor destruction.
- Accessibility.

Frontend tidak memiliki kewenangan menentukan apakah HTML aman untuk disimpan.

### 2.2 Backend Responsibilities

Backend bertanggung jawab terhadap:

- Input validation.
- Server-side authorization.
- HTML parsing.
- HTML sanitization.
- URL protocol validation.
- Persistence.
- Safe HTML rendering.

Semua request harus melalui proses sanitasi server, termasuk request yang tidak berasal dari editor resmi.

---

## 3. Frontend Editor

### 3.1 Editor Engine

Proposal utama menggunakan Tiptap yang dibangun di atas ProseMirror.

Pertimbangannya:

- Tidak mengharuskan penggunaan React atau Vue.
- Mendukung penggunaan JavaScript secara langsung.
- Memiliki document schema.
- Mendukung extension-based architecture.
- Menyediakan mekanisme command dan transaction.
- Dapat diintegrasikan dengan HTML form biasa.

Referensi:

- Tiptap: https://tiptap.dev/
- ProseMirror: https://prosemirror.net/

Editor engine harus diisolasi di dalam adapter Loco Admin.

Tujuannya agar implementasi Form Builder tidak bergantung langsung terhadap API internal Tiptap.

Contoh struktur konseptual:

```text
rich-text/
├── editor/
│   ├── adapter.js
│   ├── lifecycle.js
│   ├── commands.js
│   └── schema.js
│
├── toolbar/
│   ├── toolbar.js
│   └── buttons.js
│
├── integration/
│   ├── alpine.js
│   └── htmx.js
│
└── styles/
    └── editor.css
```

Struktur tersebut merupakan rancangan awal, bukan kewajiban untuk langsung membuat banyak file.

### 3.2 Initial Editor Features

Fitur MVP:

| Feature | Priority |
|---|---|
| Paragraph | P0 |
| Bold | P0 |
| Italic | P0 |
| Underline | P0 |
| Strikethrough | P0 |
| Heading 1-3 | P0 |
| Ordered List | P0 |
| Bullet List | P0 |
| Blockquote | P0 |
| Hyperlink | P0 |
| Undo | P0 |
| Redo | P0 |
| Horizontal Rule | P1 |
| Text Alignment | P1 |
| Code Block | P1 |
| Table | P1 |
| Image | P2 |
| Video Embed | P2 |

P0 menjadi persyaratan MVP.

Fitur P1 dan P2 tidak boleh otomatis aktif hanya karena editor engine mendukungnya.

### 3.3 Explicit Editor Schema

Editor harus menggunakan schema yang eksplisit.

Setiap node dan mark yang didukung harus didefinisikan secara jelas.

Contoh konseptual:

```javascript
const editorSchema = {
    nodes: [
        "paragraph",
        "heading",
        "bulletList",
        "orderedList",
        "listItem",
        "blockquote",
        "horizontalRule",
        "codeBlock",
        "text",
    ],

    marks: [
        "bold",
        "italic",
        "underline",
        "strike",
        "link",
        "code",
    ],
};
```

Schema tersebut hanya ilustrasi struktur konfigurasi.

Implementasi sebenarnya harus mengikuti API schema dari editor engine yang digunakan.

Aturan penting:

- Node yang tidak diaktifkan tidak boleh dianggap sebagai fitur resmi.
- Extension harus didaftarkan secara eksplisit.
- HTML hasil editor harus sesuai dengan kontrak sanitizer.
- Perubahan schema harus mempertimbangkan kompatibilitas konten lama.

---

## 4. Toolbar Architecture

Toolbar merupakan komponen terpisah dari editor engine.

Tanggung jawabnya hanya menyediakan kontrol terhadap command editor.

Contoh toolbar:

```text
┌───────────────────────────────────────────────┐
│ B  I  U  S  │ H1 H2 H3 │ UL OL │ Link │ Undo │
├───────────────────────────────────────────────┤
│                                               │
│  Start writing your content...                │
│                                               │
│                                               │
│                                               │
└───────────────────────────────────────────────┘
```

### 4.1 Toolbar Configuration

Developer harus dapat menentukan toolbar melalui konfigurasi Form Field.

Contoh konseptual:

```rust
Form::new()
    .field(
        RichText::new("content")
            .label("Content")
            .required()
            .toolbar([
                Toolbar::Bold,
                Toolbar::Italic,
                Toolbar::Underline,
                Toolbar::Heading,
                Toolbar::BulletList,
                Toolbar::OrderedList,
                Toolbar::Link,
                Toolbar::Blockquote,
                Toolbar::Undo,
                Toolbar::Redo,
            ])
    );
```

Konfigurasi harus menghasilkan toolbar berdasarkan fitur yang memang diaktifkan.

### 4.2 Toolbar Behavior

Toolbar harus:

- Menampilkan active state.
- Menampilkan disabled state ketika command tidak tersedia.
- Mempertahankan fokus editor saat tombol toolbar digunakan.
- Mendukung keyboard navigation.
- Menyediakan accessible labels.
- Tidak melakukan full-page request untuk setiap interaksi.

Toolbar tidak boleh melakukan modifikasi HTML secara manual melalui string concatenation.

Semua perubahan konten harus melalui command dan transaction editor engine.

---

## 5. Form Integration

Editor harus dapat digunakan seperti Form Field biasa.

Contoh penggunaan konseptual:

```rust
Form::new()
    .field(
        RichText::new("content")
            .label("Article Content")
            .required()
            .placeholder("Start writing...")
    );
```

### 5.1 HTML Structure

Contoh struktur HTML:

```html
<div
    class="loco-rich-text"
    data-rich-text
    data-field="content"
>
    <div
        class="loco-rich-text__toolbar"
        role="toolbar"
        aria-label="Text formatting"
    >
        <!-- Toolbar buttons -->
    </div>

    <div
        class="loco-rich-text__content"
        data-editor-content
    ></div>

    <input
        type="hidden"
        name="content"
        data-editor-input
    >
</div>
```

Hidden input menyimpan HTML yang akan dikirim bersama form.

Nilai hidden input harus disinkronkan dengan konten editor sebelum form dikirim.

### 5.2 Initial Content

Jika database memiliki konten sebelumnya:

1. Server mengambil konten yang tersimpan.
2. Server memastikan konten melalui jalur sanitasi yang dipercaya.
3. Konten dirender sebagai initial editor value.
4. JavaScript menginisialisasi editor.
5. Editor menampilkan konten yang dapat diedit.

Jangan memasukkan HTML mentah ke dalam atribut HTML tanpa encoding yang benar.

Gunakan mekanisme server-side rendering yang aman.

---

## 6. HTML Sanitizer

### 6.1 Sanitizer Engine

Proposal menggunakan Ammonia sebagai HTML sanitizer berbasis Rust.

Referensi:

https://docs.rs/ammonia/latest/ammonia/

Alasan pemilihan:

- Dirancang untuk sanitasi HTML.
- Mendukung konfigurasi allowlist.
- Memiliki dukungan filtering elemen dan atribut.
- Mendukung kebijakan URL.
- Dapat digunakan secara langsung dalam backend Rust.

Sanitizer harus menjadi subsystem backend yang terpisah dari frontend editor.

### 6.2 Default HTML Allowlist

Allowlist awal:

| Element | Purpose |
|---|---|
| `p` | Paragraph |
| `br` | Line break |
| `strong` | Bold |
| `b` | Bold |
| `em` | Italic |
| `i` | Italic |
| `u` | Underline |
| `s` | Strikethrough |
| `del` | Deleted text |
| `h1` | Heading 1 |
| `h2` | Heading 2 |
| `h3` | Heading 3 |
| `ul` | Unordered list |
| `ol` | Ordered list |
| `li` | List item |
| `blockquote` | Blockquote |
| `a` | Hyperlink |
| `hr` | Horizontal rule |
| `pre` | Preformatted text |
| `code` | Inline/code block |

Elemen lain harus ditolak kecuali terdapat kebutuhan yang jelas dan telah melalui evaluasi keamanan.

### 6.3 Attribute Allowlist

Allowlist awal:

| Attribute | Element |
|---|---|
| `href` | `a` |
| `title` | `a` |

Atribut tambahan hanya dapat diaktifkan melalui kebijakan eksplisit.

Atribut berikut tidak diperbolehkan secara default:

- `onclick`
- `onerror`
- `onload`
- `onmouseover`
- `style`
- `srcdoc`
- Arbitrary `data-*`
- Arbitrary `aria-*`

Atribut event handler tidak boleh diterima.

Inline CSS tidak diperbolehkan pada preset default.

### 6.4 URL Scheme Allowlist

URL protocol yang diizinkan:

```text
https
http
mailto
```

URL dengan skema berikut harus ditolak:

```text
javascript:
vbscript:
data:
file:
```

URL relatif dapat didukung melalui kebijakan terpisah.

Sanitizer tidak boleh hanya mengandalkan pemeriksaan string sederhana.

Validasi harus menggunakan mekanisme URL parsing dan kebijakan URL dari sanitizer.

### 6.5 Dangerous HTML Examples

Contoh input berbahaya:

```html
<script>alert('XSS')</script>

<img src="invalid" onerror="alert(1)">

<a href="javascript:alert(1)">Click me</a>

<div onclick="alert(1)">
    Dangerous content
</div>

<iframe src="https://example.com"></iframe>

<svg onload="alert(1)"></svg>
```

HTML tersebut tidak boleh menghasilkan executable content setelah proses sanitasi.

Sanitizer harus diuji menggunakan payload XSS, bukan hanya contoh HTML biasa.

---

## 7. Sanitizer Presets

Loco Admin dapat menyediakan beberapa preset.

| Preset | Description |
|---|---|
| Plain | Basic text formatting |
| Default | General rich text |
| Article | Content-oriented HTML |
| Extended | Explicitly enabled additional elements |

### 7.1 Plain

Untuk konten sederhana:

- Paragraph.
- Bold.
- Italic.
- Line break.
- Link.

### 7.2 Default

Preset utama untuk kebutuhan administrasi:

- Paragraph.
- Heading.
- Lists.
- Blockquote.
- Link.
- Basic formatting.
- Horizontal rule.

### 7.3 Article

Untuk konten editorial:

- Default elements.
- Code block.
- Table jika telah diaktifkan.
- Additional semantic elements sesuai konfigurasi.

### 7.4 Extended

Untuk kebutuhan khusus.

Preset ini tidak berarti unrestricted HTML.

Setiap tambahan harus memiliki:

1. Explicit element allowlist.
2. Explicit attribute allowlist.
3. URL policy.
4. Security tests.
5. Compatibility review.

Tidak boleh tersedia preset yang secara diam-diam menonaktifkan sanitasi.

---

## 8. Backend Sanitization Pipeline

Semua input HTML harus melalui server-side sanitization.

Proses yang diusulkan:

```text
Incoming Request
      |
      v
Request Parsing
      |
      v
Field Validation
      |
      v
Authorization
      |
      v
HTML Size Limit
      |
      v
HTML Sanitizer
      |
      v
Sanitized HTML
      |
      v
Domain Validation
      |
      v
Database Persistence
```

### 8.1 Processing Rules

1. Request harus diproses menggunakan parser HTML yang sesuai.
2. Input size harus dibatasi sebelum sanitasi.
3. Sanitizer harus menggunakan preset yang ditentukan developer.
4. URL harus melalui kebijakan validasi.
5. Output sanitizer menjadi nilai yang boleh diteruskan ke persistence layer.
6. Validasi domain tetap menjadi tanggung jawab aplikasi.
7. Kegagalan sanitasi atau parsing harus menghasilkan error yang aman.
8. Jangan menyimpan input mentah sebagai konten yang siap dirender.

### 8.2 Sanitization at Persistence Boundary

Sanitasi sebaiknya dilakukan pada batas persistence atau service yang menangani penulisan konten.

Jangan hanya mengandalkan frontend Form Builder.

Alasannya, data dapat berasal dari:

- Admin form.
- API.
- Import.
- Background job.
- Internal application service.
- Custom page.

Seluruh jalur penulisan harus menggunakan kontrak keamanan yang sama.

### 8.3 Avoid Double Sanitization

Sanitasi berulang dapat mengubah format konten yang valid atau menyebabkan perubahan HTML yang tidak diinginkan.

Gunakan satu jalur sanitasi yang jelas untuk setiap operasi penulisan.

Namun, data lama yang belum diketahui asal dan status sanitasi tetap harus diperlakukan sebagai untrusted.

---

## 9. HTML Rendering Policy

HTML yang berasal dari database tidak otomatis aman.

Loco Admin harus memiliki aturan rendering yang jelas.

### Rules

- Hanya konten yang telah melalui jalur sanitasi tepercaya yang boleh dirender sebagai HTML.
- Raw HTML dari request tidak boleh langsung dirender.
- Jangan mengandalkan `innerHTML` untuk memproses data yang belum disanitasi.
- Gunakan escaping untuk konten yang dimaksudkan sebagai plain text.
- Konten hasil sanitasi harus dibedakan secara konseptual dari string biasa.

Jika memungkinkan, gunakan tipe internal yang membedakan HTML biasa dan HTML yang telah disanitasi.

Contoh konseptual:

```rust
pub struct SanitizedHtml(String);
```

Tipe tersebut bukan pengganti sanitizer.

Pembuatan `SanitizedHtml` harus dikontrol agar tidak sembarang string dapat dianggap aman.

---

## 10. HTMX Integration

HTMX dapat mengganti elemen DOM setelah request selesai.

Karena itu, editor harus memiliki lifecycle yang jelas.

### 10.1 Initialization

Editor harus dapat diinisialisasi ketika:

- Initial page load.
- HTMX fragment insertion.
- Form modal dibuka.
- Dynamic form section ditambahkan.

### 10.2 Cleanup

Editor harus dihancurkan ketika elemen DOM yang menampungnya dilepas.

Event HTMX yang perlu diperhatikan:

- `htmx:afterSwap`
- `htmx:beforeCleanupElement`

Lifecycle yang diharapkan:

```text
DOM Inserted
     |
     v
Detect RichText Fields
     |
     v
Initialize Editor
     |
     v
Editor Active
     |
     v
DOM Cleanup
     |
     v
Destroy Editor
     |
     v
Release References
```

Jangan mengandalkan event initialization saja.

Implementasi harus mencegah editor instance ganda.

### 10.3 Duplicate Initialization Protection

Setiap editor instance harus memiliki lifecycle state.

Contoh konseptual:

```javascript
const editorInstances = new WeakMap();

function initializeEditor(element) {
    if (editorInstances.has(element)) {
        return;
    }

    const instance = createEditor(element);

    editorInstances.set(element, instance);
}

function destroyEditor(element) {
    const instance = editorInstances.get(element);

    if (!instance) {
        return;
    }

    instance.destroy();
    editorInstances.delete(element);
}
```

Implementasi aktual harus memastikan seluruh listener dan referensi yang dibuat oleh adapter ikut dibersihkan.

### 10.4 Form Synchronization

Sebelum form dikirim:

1. Ambil konten terbaru dari editor.
2. Sinkronkan ke hidden input.
3. Pastikan nilai form sudah tersedia.
4. Lanjutkan proses submission.

Jangan menganggap hidden input selalu berisi nilai terbaru.

---

## 11. Alpine.js Integration

Alpine.js dapat digunakan sebagai lifecycle coordinator dan pengelola UI lokal.

Namun, editor engine tetap bertanggung jawab terhadap editing state.

Alpine tidak boleh membuat salinan state editor yang tidak diperlukan.

Tanggung jawab Alpine:

- Component initialization.
- Toolbar visibility.
- Dropdown state.
- Modal integration.
- Local UI interaction.
- Component destruction.

Tanggung jawab editor engine:

- Document state.
- Selection.
- Transactions.
- Commands.
- Undo/redo history.

Hindari dua sistem state yang saling bersaing.

---

## 12. Resource Management

Editor merupakan komponen frontend yang dapat mempertahankan DOM reference, event listener, observer, dan internal state.

Karena itu, resource management harus menjadi bagian dari implementasi.

### Requirements

- Satu DOM element hanya memiliki satu active editor instance.
- Editor harus memiliki destroy lifecycle.
- Event listener harus dibersihkan.
- Observer harus dihentikan.
- Timer harus dibatalkan.
- Tidak boleh ada polling tanpa kebutuhan.
- Tidak boleh ada global reference yang mempertahankan detached DOM.
- Editor tidak boleh menginisialisasi ulang seluruh halaman ketika satu fragment berubah.

Pada server, HTML yang dihasilkan harus memiliki lifecycle request yang normal.

Tidak diperlukan HTML garbage collector khusus.

Fokus pengendalian resource berada pada:

- Batas ukuran input.
- Batas concurrency.
- Batas parsing workload.
- Query dan request timeout.
- Cache yang memiliki batas kapasitas.

---

## 13. Image and Media Support

Image dan media tidak termasuk MVP.

Fitur tersebut harus memiliki kontrak keamanan tersendiri.

### 13.1 Image Upload Requirements

Jika image upload diaktifkan:

- MIME validation.
- File signature validation.
- Maximum file size.
- Allowed image formats.
- Storage isolation.
- Randomized storage names.
- Safe URL generation.
- Upload authorization.
- Cleanup untuk file yang tidak lagi digunakan.

Jangan mempercayai MIME type dari browser saja.

### 13.2 Image HTML Policy

Jika image diaktifkan, elemen `img` dan atribut yang diperlukan harus ditambahkan secara eksplisit ke sanitizer policy.

URL gambar harus mengikuti kebijakan sumber gambar yang telah ditentukan.

Hindari mengizinkan seluruh `src` tanpa validasi.

### 13.3 Video Embed

Video embed tidak boleh menggunakan arbitrary iframe HTML.

Jika diperlukan, implementasikan melalui daftar provider yang didukung dan validasi URL provider.

---

## 14. Developer API

Rich Text harus menjadi Form Field resmi.

Contoh konseptual:

```rust
Form::new()
    .field(
        RichText::new("content")
            .label("Content")
            .required()
            .placeholder("Start writing...")
            .toolbar([
                Toolbar::Bold,
                Toolbar::Italic,
                Toolbar::Underline,
                Toolbar::Heading,
                Toolbar::BulletList,
                Toolbar::OrderedList,
                Toolbar::Link,
                Toolbar::Blockquote,
                Toolbar::Undo,
                Toolbar::Redo,
            ])
            .sanitizer(RichTextSanitizer::Default)
    );
```

### 14.1 Proposed API Components

| API | Responsibility |
|---|---|
| `RichText` | Main form field |
| `Toolbar` | Toolbar configuration |
| `RichTextSanitizer` | Sanitizer preset |
| `RichTextSchema` | Supported content schema |
| `RichTextConfig` | Editor configuration |
| `SanitizedHtml` | Trusted sanitized HTML representation |

Nama API di atas merupakan proposal dan belum menjadi kontrak implementasi final.

### 14.2 Configuration Principles

- Explicit feature activation.
- Secure defaults.
- No arbitrary HTML by default.
- No implicit extension loading.
- Server-side sanitization cannot be disabled accidentally.
- Editor configuration must remain separate from persistence logic.

---

## 15. Accessibility

Editor harus dapat digunakan tanpa bergantung sepenuhnya pada mouse.

Persyaratan:

- Keyboard navigation.
- Accessible toolbar labels.
- Focus visibility.
- Proper ARIA roles.
- Accessible error messages.
- Screen reader compatibility.
- Visible active formatting state.
- Sufficient color contrast.
- Respect `prefers-reduced-motion`.

Jika JavaScript gagal, form harus memberikan fallback yang masuk akal, misalnya textarea yang tetap dapat digunakan untuk mengedit konten.

---

## 16. Security Requirements

Security requirements merupakan bagian wajib dari implementasi.

| ID | Requirement | Priority |
|---|---|---|
| RT-SEC-001 | Server-side HTML sanitization | Critical |
| RT-SEC-002 | Explicit HTML allowlist | Critical |
| RT-SEC-003 | Attribute allowlist | Critical |
| RT-SEC-004 | URL scheme validation | Critical |
| RT-SEC-005 | Input size limits | High |
| RT-SEC-006 | No arbitrary JavaScript | Critical |
| RT-SEC-007 | No arbitrary inline CSS | High |
| RT-SEC-008 | Safe HTML rendering | Critical |
| RT-SEC-009 | Sanitizer regression tests | Critical |
| RT-SEC-010 | Editor lifecycle cleanup | High |
| RT-SEC-011 | Upload validation | High, when enabled |
| RT-SEC-012 | Authorization for content operations | Critical |

### 16.1 XSS Protection

Sanitizer harus diuji terhadap:

- Script elements.
- Event handler attributes.
- Dangerous URL schemes.
- SVG payloads.
- Malformed HTML.
- Nested dangerous elements.
- Malicious links.
- Invalid attribute combinations.
- HTML parser edge cases.

### 16.2 Authorization

Rich Text Editor tidak memiliki kewenangan terhadap authorization.

Semua operasi create, update, delete, dan upload harus melewati policy Loco Admin.

Menyembunyikan toolbar atau tombol bukan mekanisme authorization.

---

## 17. Testing Strategy

Testing dibagi menjadi beberapa lapisan.

### 17.1 Unit Tests

Frontend:

- Editor initialization.
- Editor destruction.
- Toolbar commands.
- Form synchronization.
- Duplicate initialization prevention.
- Empty content handling.
- Initial content loading.

Backend:

- HTML sanitization.
- Allowed elements.
- Allowed attributes.
- URL scheme validation.
- Malformed HTML handling.
- Empty content handling.
- Input size limits.

### 17.2 Security Tests

Gunakan kumpulan payload XSS sebagai regression test.

Contoh:

```html
<script>alert(1)</script>

<img src=x onerror=alert(1)>

<a href="javascript:alert(1)">Click</a>

<svg onload=alert(1)></svg>

<iframe src="javascript:alert(1)"></iframe>
```

Pastikan tidak ada executable payload yang lolos ke output sanitasi.

Test juga URL encoding, entity encoding, malformed tags, dan nested markup.

### 17.3 Integration Tests

- Create content.
- Update content.
- Render sanitized content.
- Submit melalui HTMX.
- Submit melalui native HTML form.
- Validate content ketika JavaScript tidak tersedia.
- Verify authorization.
- Verify persistence behavior.

### 17.4 Browser Tests

- Initial editor loading.
- HTMX fragment replacement.
- Modal open/close.
- Repeated editor initialization.
- Editor cleanup.
- Keyboard interaction.
- Toolbar behavior.
- Form submission.
- Accessibility checks.

### 17.5 Performance Tests

Uji:

- Initial editor initialization.
- Multiple editors on one page.
- Large content handling.
- Repeated HTMX swaps.
- Sanitizer processing time.
- Memory behavior during repeated initialization and destruction.

Jangan hanya mengukur kecepatan editor.

Perhatikan juga memory retention dan lifecycle correctness.

---

## 18. Compatibility and Content Evolution

Editor schema dan sanitizer policy dapat berubah seiring perkembangan framework.

Karena itu, perubahan allowlist harus diperlakukan sebagai perubahan kontrak konten.

Contoh:

```text
Sanitizer Policy v1
    |
    v
Stored HTML Content
    |
    v
Sanitizer Policy v2
    |
    v
Compatibility Evaluation
```

Aturan:

1. Jangan mengubah konten lama secara otomatis tanpa alasan.
2. Perubahan allowlist harus disertai regression tests.
3. Penambahan elemen baru harus mempertimbangkan konten lama.
4. Sanitizer policy harus memiliki versi atau identitas konfigurasi yang dapat ditelusuri.
5. Jika diperlukan migrasi konten, lakukan melalui proses eksplisit dan dapat diuji.

Versi policy tidak harus langsung disimpan pada setiap record dalam MVP, tetapi desain harus memungkinkan hal tersebut di masa depan.

---

## 19. Implementation Roadmap

### Phase 1: Basic Editor

Scope:

- Integrate editor engine.
- Implement editor adapter.
- Basic toolbar.
- Paragraph and formatting.
- Hidden input synchronization.
- Form Builder integration.

Acceptance criteria:

- Editor dapat digunakan pada form Loco Admin.
- Konten dapat dikirim melalui form.
- Tidak ada ketergantungan React/Vue.
- Editor dapat dihancurkan dengan benar.

### Phase 2: Sanitizer

Scope:

- Integrate Ammonia.
- Default allowlist.
- Attribute policy.
- URL policy.
- Sanitization pipeline.
- Persistence integration.

Acceptance criteria:

- HTML disanitasi di server.
- Dangerous HTML tidak dapat dieksekusi.
- Konten aman dapat disimpan.
- Sanitizer memiliki regression tests.

### Phase 3: HAT Integration

Scope:

- Alpine integration.
- HTMX lifecycle.
- Duplicate initialization protection.
- DOM cleanup.
- Accessibility.
- Native form fallback.

Acceptance criteria:

- Editor tidak mengalami duplicate initialization.
- HTMX replacement tidak menyebabkan instance tertinggal.
- Editor dapat digunakan dalam modal.
- Form tetap memiliki fallback yang layak.

### Phase 4: Advanced Features

Scope:

- Table.
- Code block.
- Extended schema.
- Image upload.
- Media integration.
- Additional sanitizer presets.

Acceptance criteria:

- Setiap fitur memiliki explicit schema.
- Setiap fitur memiliki sanitizer policy.
- Security tests tersedia.
- Resource limits diterapkan.

---

## 20. Final Architectural Decisions

Keputusan awal yang diusulkan:

| Area | Decision |
|---|---|
| Editor Architecture | Adapter-based |
| Editor Engine | Tiptap / ProseMirror |
| Frontend Runtime | Vanilla JavaScript |
| UI Integration | Alpine.js |
| Request Integration | HTMX |
| Styling | Tailwind CSS |
| Sanitizer | Ammonia |
| Sanitization Strategy | Server-side allowlist |
| Persistence | Sanitized HTML |
| Form Integration | Native Form Builder Field |
| Image Upload | Deferred |
| Arbitrary HTML | Not supported by default |
| SPA Dependency | Not required |

### Architectural Principles

1. Editor engine is replaceable.
2. Sanitizer policy is authoritative.
3. Frontend validation is never a security boundary.
4. HTML schema must be explicit.
5. Every HTML write path must follow the same security contract.
6. DOM lifecycle must be deterministic.
7. HTMX integration must not leak editor instances.
8. Resource consumption must remain bounded.
9. Advanced features require explicit security review.
10. Compatibility must be considered before changing stored HTML behavior.

---

## 21. Conclusion

Rich Text Editor pada Loco Admin harus diperlakukan sebagai komponen framework, bukan sekadar JavaScript widget.

Editor menyediakan pengalaman penulisan yang baik, tetapi keamanan dan integritas konten tetap berada di bawah kendali backend Loco Admin.

Pemisahan frontend editor dan backend sanitizer memungkinkan Loco Admin mengganti teknologi editor tanpa mengubah kontrak keamanan atau persistence layer.

Target akhirnya adalah Rich Text Editor yang:

- Native terhadap Form Builder Loco Admin.
- Kompatibel dengan HTMX dan Alpine.js.
- Tidak membutuhkan SPA.
- Aman secara default.
- Memiliki lifecycle yang jelas.
- Memiliki penggunaan resource yang terkendali.
- Dapat dikembangkan tanpa mengorbankan stabilitas framework.

**Core principle: The editor controls the writing experience. The server controls the content contract.**