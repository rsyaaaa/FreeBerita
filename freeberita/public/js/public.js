(() => {
    const BOOKMARK_KEY = 'freeberita_bookmarks_v1';

    const escapeHtml = (str) => {
        if (str === null || str === undefined) return '';
        return String(str)
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#39;');
    };

    const readBookmarks = () => {
        try {
            const raw = localStorage.getItem(BOOKMARK_KEY);
            const parsed = raw ? JSON.parse(raw) : [];
            return Array.isArray(parsed) ? parsed : [];
        } catch {
            return [];
        }
    };

    const writeBookmarks = (items) => {
        try {
            localStorage.setItem(BOOKMARK_KEY, JSON.stringify(items));
        } catch {
            // Ignore storage quota errors silently
        }
        updateBookmarkCount();
    };

    const updateBookmarkCount = () => {
        const count = readBookmarks().length;
        document.querySelectorAll('[data-bookmark-count]').forEach((el) => {
            el.textContent = String(count);
        });
    };

    const buildPlaceholderHtml = (sourceName, compact = false) => `
        <div class="vb-placeholder ${compact ? 'vb-placeholder--compact' : ''}">
            <span class="vb-overline" style="color: #EF4444;">${escapeHtml(sourceName || 'FREEBERITA')}</span>
            <span class="vb-placeholder__mark">FREEBERITA<span class="vb-logo-dot">.</span></span>
        </div>
    `;

    const buildCardMediaHtml = (article) => {
        if (article.thumbnail) {
            return `<img src="${escapeHtml(article.thumbnail)}" alt="${escapeHtml(article.title)}" loading="lazy" data-fallback-source="${escapeHtml(article.source_name)}">`;
        }
        return buildPlaceholderHtml(article.source_name, false);
    };

    const attachImageFallbacks = (root = document) => {
        root.querySelectorAll('img[data-fallback-source]').forEach((img) => {
            if (img.dataset.fallbackBound) return;
            img.dataset.fallbackBound = '1';
            img.addEventListener('error', () => {
                const parent = img.parentElement;
                if (!parent) return;
                const compact = img.dataset.fallbackCompact === '1';
                parent.innerHTML = buildPlaceholderHtml(img.dataset.fallbackSource, compact);
            });
        });
    };

    const renderNewsCard = (article) => `
        <a href="/preview/${article.id}" target="_blank" rel="noopener" class="vb-news-card">
            <div class="vb-news-card__media">
                ${buildCardMediaHtml(article)}
            </div>
            <div class="vb-news-card__body">
                <div class="vb-overline" style="color: var(--vb-secondary);">${escapeHtml(article.category_name)}</div>
                <h3 class="vb-news-card__title">${escapeHtml(article.title)}</h3>
                <p class="vb-news-card__summary">${escapeHtml(article.summary)}</p>
                <div class="vb-news-card__meta">
                    <span>${escapeHtml(article.source_name)}</span>
                    <span class="vb-mono">${escapeHtml(article.relative_time)}</span>
                </div>
            </div>
        </a>
    `;

    const renderSidebarItem = (article) => `
        <a href="/preview/${article.id}" target="_blank" rel="noopener" class="vb-sidebar-item">
            <div class="vb-sidebar-item__thumb">
                ${
                    article.thumbnail
                        ? `<img src="${escapeHtml(article.thumbnail)}" alt="${escapeHtml(article.title)}" loading="lazy" data-fallback-source="${escapeHtml(article.source_name)}" data-fallback-compact="1">`
                        : buildPlaceholderHtml(article.source_name, true)
                }
            </div>
            <div>
                <div class="vb-overline" style="color: var(--vb-secondary);">${escapeHtml(article.category_name)}</div>
                <div class="vb-sidebar-item__title">${escapeHtml(article.title)}</div>
                <div class="vb-caption">${escapeHtml(article.relative_time)} &bull; ${escapeHtml(article.source_name)}</div>
            </div>
        </a>
    `;

    // 1. Home Sidebar TERKINI / TERPOPULER async switcher with skeleton
    const sidebarList = document.getElementById('home-sidebar-list');
    const sidebarSkeleton = document.getElementById('home-sidebar-skeleton');
    const tabButtons = document.querySelectorAll('[data-home-tab]');

    if (sidebarList && tabButtons.length > 0) {
        const excludeId = sidebarList.dataset.excludeId || '';
        tabButtons.forEach((btn) => {
            btn.addEventListener('click', async (event) => {
                event.preventDefault();
                const tab = btn.dataset.homeTab;
                if (!tab) return;

                tabButtons.forEach((other) => {
                    other.classList.toggle('is-active', other.dataset.homeTab === tab);
                });

                const url = new URL(window.location.href);
                url.searchParams.set('tab', tab);
                window.history.replaceState({}, '', url.toString());

                if (sidebarSkeleton) sidebarSkeleton.style.display = 'block';
                sidebarList.style.display = 'none';

                try {
                    const query = new URLSearchParams({ tab });
                    if (excludeId) query.set('exclude_id', excludeId);
                    const res = await fetch(`/api/public/feed?${query.toString()}`);
                    if (res.ok) {
                        const data = await res.json();
                        if (Array.isArray(data.articles) && data.articles.length > 0) {
                            sidebarList.innerHTML = data.articles.map(renderSidebarItem).join('');
                        } else {
                            sidebarList.innerHTML =
                                '<div class="vb-caption" style="padding: 24px; text-align: center;">Belum ada berita tersedia.</div>';
                        }
                        attachImageFallbacks(sidebarList);
                    }
                } finally {
                    if (sidebarSkeleton) sidebarSkeleton.style.display = 'none';
                    sidebarList.style.display = 'flex';
                }
            });
        });
    }

    // 2. "Muat Lebih Banyak" batch loader for Category and Search pages
    const loadMoreBtn = document.getElementById('load-more-btn');
    const feedGrid = document.getElementById('public-feed-grid');
    const feedSkeleton = document.getElementById('feed-load-skeleton');

    if (loadMoreBtn && feedGrid) {
        loadMoreBtn.addEventListener('click', async () => {
            const offset = Number(loadMoreBtn.dataset.offset || '0');
            const category = loadMoreBtn.dataset.category || '';
            const source = loadMoreBtn.dataset.source || '';
            const q = loadMoreBtn.dataset.query || '';

            loadMoreBtn.disabled = true;
            loadMoreBtn.textContent = 'MEMUAT...';
            if (feedSkeleton) feedSkeleton.style.display = 'grid';

            try {
                const params = new URLSearchParams({ offset: String(offset) });
                if (category) params.set('category', category);
                if (source) params.set('source', source);
                if (q) params.set('q', q);

                const res = await fetch(`/api/public/articles?${params.toString()}`);
                if (res.ok) {
                    const data = await res.json();
                    if (Array.isArray(data.articles) && data.articles.length > 0) {
                        const fragment = document.createElement('div');
                        fragment.innerHTML = data.articles.map(renderNewsCard).join('');
                        while (fragment.firstElementChild) {
                            feedGrid.appendChild(fragment.firstElementChild);
                        }
                        attachImageFallbacks(feedGrid);
                        loadMoreBtn.dataset.offset = String(offset + data.articles.length);
                    }
                    if (!data.has_more) {
                        loadMoreBtn.style.display = 'none';
                    }
                }
            } finally {
                if (feedSkeleton) feedSkeleton.style.display = 'none';
                loadMoreBtn.disabled = false;
                loadMoreBtn.textContent = 'MUAT LEBIH BANYAK';
            }
        });
    }

    // 3. Preview page: Bookmark toggle + Copy Link
    const bookmarkToggleBtn = document.getElementById('preview-bookmark-btn');
    if (bookmarkToggleBtn) {
        const payloadEl = document.getElementById('preview-article-data');
        if (payloadEl) {
            const articleData = JSON.parse(payloadEl.textContent || '{}');
            const syncButtonLabel = () => {
                const saved = readBookmarks().some((item) => item.id === articleData.id);
                bookmarkToggleBtn.textContent = saved ? 'TERSIMPAN DI BOOKMARK ✓' : 'SIMPAN KE BOOKMARK';
                bookmarkToggleBtn.classList.toggle('vb-btn--primary', saved);
                bookmarkToggleBtn.classList.toggle('vb-btn--secondary', !saved);
            };

            syncButtonLabel();

            bookmarkToggleBtn.addEventListener('click', () => {
                const current = readBookmarks();
                const exists = current.some((item) => item.id === articleData.id);
                const next = exists
                    ? current.filter((item) => item.id !== articleData.id)
                    : [articleData, ...current];
                writeBookmarks(next);
                syncButtonLabel();
            });
        }
    }

    const copyLinkBtn = document.getElementById('preview-copy-btn');
    if (copyLinkBtn) {
        copyLinkBtn.addEventListener('click', async () => {
            try {
                await navigator.clipboard.writeText(window.location.href);
                copyLinkBtn.textContent = 'TAUTAN DISALIN ✓';
                setTimeout(() => {
                    copyLinkBtn.textContent = 'SALIN TAUTAN';
                }, 2000);
            } catch {
                copyLinkBtn.textContent = 'SALIN MANUAL DARI ADDRESS BAR';
            }
        });
    }

    // 4. Bookmark page (/bookmark) localStorage hydration with skeleton
    const bookmarkContainer = document.getElementById('bookmark-list-container');
    const bookmarkSkeleton = document.getElementById('bookmark-skeleton');
    const clearBookmarksBtn = document.getElementById('clear-bookmarks-btn');

    const renderBookmarkPage = () => {
        if (!bookmarkContainer) return;
        const items = readBookmarks();

        if (clearBookmarksBtn) {
            clearBookmarksBtn.style.display = items.length > 0 ? 'inline-flex' : 'none';
        }

        if (items.length === 0) {
            bookmarkContainer.innerHTML = `
                <div class="vb-card" style="text-align: center; padding: 48px 24px; border-color: var(--vb-primary);">
                    <div class="vb-overline" style="color: var(--vb-secondary);">Daftar Bacaan Kosong</div>
                    <h2 class="vb-subhead" style="margin: 10px 0;">Belum Ada Berita Tersimpan</h2>
                    <p class="vb-body-small" style="color: var(--vb-text-secondary); margin-bottom: 20px;">
                        Buka berita apa saja lalu klik "Simpan ke Bookmark" untuk menyimpannya di browser Anda tanpa login.
                    </p>
                    <a href="/" class="vb-btn vb-btn--primary">JELAJAHI BERITA</a>
                </div>
            `;
            return;
        }

        bookmarkContainer.innerHTML = `
            <div class="vb-cards-grid-3">
                ${items
                    .map(
                        (item) => `
                    <article class="vb-news-card">
                        <a href="/preview/${item.id}" target="_blank" rel="noopener" class="vb-news-card__media">
                            ${buildCardMediaHtml(item)}
                        </a>
                        <div class="vb-news-card__body">
                            <div class="vb-overline" style="color: var(--vb-secondary);">${escapeHtml(item.category_name || 'BERITA')}</div>
                            <a href="/preview/${item.id}" target="_blank" rel="noopener">
                                <h3 class="vb-news-card__title">${escapeHtml(item.title)}</h3>
                            </a>
                            <div class="vb-caption">${escapeHtml(item.source_name)} &bull; ${escapeHtml(item.published_label || '')}</div>
                            <div class="vb-actions-row" style="margin-top: auto; padding-top: 12px;">
                                <a href="/preview/${item.id}" target="_blank" rel="noopener" class="vb-btn vb-btn--primary vb-btn--sm">Baca Preview</a>
                                ${
                                    item.link
                                        ? `<a href="${escapeHtml(item.link)}" target="_blank" rel="noopener noreferrer" class="vb-btn vb-btn--secondary vb-btn--sm">Sumber Asli</a>`
                                        : ''
                                }
                                <button type="button" class="vb-btn vb-btn--destructive vb-btn--sm" data-remove-bookmark="${item.id}">Hapus</button>
                            </div>
                        </div>
                    </article>
                `
                    )
                    .join('')}
            </div>
        `;

        attachImageFallbacks(bookmarkContainer);

        bookmarkContainer.querySelectorAll('[data-remove-bookmark]').forEach((btn) => {
            btn.addEventListener('click', () => {
                const id = Number(btn.getAttribute('data-remove-bookmark'));
                writeBookmarks(readBookmarks().filter((item) => item.id !== id));
                renderBookmarkPage();
            });
        });
    };

    if (bookmarkContainer) {
        if (bookmarkSkeleton) bookmarkSkeleton.style.display = 'grid';
        setTimeout(() => {
            if (bookmarkSkeleton) bookmarkSkeleton.style.display = 'none';
            renderBookmarkPage();
        }, 120);

        if (clearBookmarksBtn) {
            clearBookmarksBtn.addEventListener('click', () => {
                writeBookmarks([]);
                renderBookmarkPage();
            });
        }
    }

    updateBookmarkCount();
    attachImageFallbacks(document);
})();
