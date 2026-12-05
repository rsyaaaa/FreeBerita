(() => {
    const isGifUrl = (value) => {
        if (!value) return false;
        const lower = value.trim().toLowerCase();
        return (
            lower.includes('.gif') ||
            lower.includes('image/gif') ||
            lower.includes('format=gif') ||
            lower.includes('fm=gif')
        );
    };

    // Loading skeleton trigger on forms or buttons marked with data-loading-target
    document.addEventListener('submit', (event) => {
        const form = event.target;
        if (!(form instanceof HTMLFormElement)) return;

        const targetSelector = form.dataset.loadingTarget;
        if (targetSelector) {
            const container = document.querySelector(targetSelector);
            if (container) {
                container.classList.add('is-loading');
            }
        }

        const submitBtn = form.querySelector('button[type="submit"][data-busy-text]');
        if (submitBtn instanceof HTMLButtonElement) {
            submitBtn.classList.add('is-busy');
            submitBtn.textContent = submitBtn.dataset.busyText || 'MEMPROSES...';
        }
    });

    // Thumbnail mode switcher (Paste URL vs Upload Lokal) + Anti-GIF validation
    const modeRadios = document.querySelectorAll('input[name="thumbnail_mode"]');
    const urlPanel = document.getElementById('thumb-url-panel');
    const uploadPanel = document.getElementById('thumb-upload-panel');
    const urlInput = document.getElementById('thumbnail_url');
    const fileInput = document.getElementById('thumbnail_file');
    const thumbPreview = document.getElementById('thumb-preview');
    const thumbPreviewImg = document.getElementById('thumb-preview-img');
    const thumbGifWarning = document.getElementById('thumb-gif-warning');

    const syncThumbMode = () => {
        const selected = document.querySelector('input[name="thumbnail_mode"]:checked');
        if (!selected || !urlPanel || !uploadPanel) return;
        const mode = selected.value;
        urlPanel.style.display = mode === 'url' ? 'block' : 'none';
        uploadPanel.style.display = mode === 'upload' ? 'block' : 'none';
    };

    if (modeRadios.length > 0) {
        modeRadios.forEach((radio) => radio.addEventListener('change', syncThumbMode));
        syncThumbMode();
    }

    if (urlInput && thumbPreview && thumbPreviewImg) {
        const updateUrlPreview = () => {
            const val = urlInput.value.trim();
            if (isGifUrl(val)) {
                if (thumbGifWarning) thumbGifWarning.style.display = 'block';
                thumbPreview.style.display = 'none';
                urlInput.classList.add('is-invalid');
                return;
            }
            if (thumbGifWarning) thumbGifWarning.style.display = 'none';
            urlInput.classList.remove('is-invalid');
            if (val.startsWith('http://') || val.startsWith('https://')) {
                thumbPreviewImg.src = val;
                thumbPreview.style.display = 'block';
            } else {
                thumbPreview.style.display = 'none';
            }
        };
        urlInput.addEventListener('input', updateUrlPreview);
        updateUrlPreview();
    }

    if (fileInput && thumbPreview && thumbPreviewImg) {
        fileInput.addEventListener('change', () => {
            const file = fileInput.files && fileInput.files[0];
            if (!file) return;
            const isGif = file.type === 'image/gif' || file.name.toLowerCase().endsWith('.gif');
            if (isGif) {
                if (thumbGifWarning) thumbGifWarning.style.display = 'block';
                fileInput.value = '';
                thumbPreview.style.display = 'none';
                return;
            }
            if (thumbGifWarning) thumbGifWarning.style.display = 'none';
            const reader = new FileReader();
            reader.onload = (e) => {
                if (e.target && typeof e.target.result === 'string') {
                    thumbPreviewImg.src = e.target.result;
                    thumbPreview.style.display = 'block';
                }
            };
            reader.readAsDataURL(file);
        });
    }

    // Category deletion reassignment reveal
    document.querySelectorAll('[data-toggle-reassign]').forEach((btn) => {
        btn.addEventListener('click', () => {
            const targetId = btn.getAttribute('data-toggle-reassign');
            const box = targetId ? document.getElementById(targetId) : null;
            if (box) {
                box.style.display = box.style.display === 'none' ? 'flex' : 'none';
            }
        });
    });
})();
