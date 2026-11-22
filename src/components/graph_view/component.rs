use dioxus::prelude::*;
use crate::content::VaultIndex;
use crate::i18n::{tr, Language};
use super::model::{generate_graph_data, TagColor};

#[component]
pub fn ObsidianGraphView() -> Element {
    let index: VaultIndex = use_context();
    let lang: Signal<Language> = use_context();
    let l = lang();

    let graph_data = use_memo(use_reactive!(|(index,)| {
        generate_graph_data(&index)
    }));

    let nodes_count = graph_data().nodes.len();
    let links_count = graph_data().links.len();
    let tag_colors: Vec<TagColor> = graph_data().tag_colors.clone();

    let json_data = serde_json::to_string(&graph_data()).unwrap_or_else(|_| "{}".to_string());

    use_effect(use_reactive!(|(json_data,)| {
        let script = format!(
            r###"
            (function() {{
                // Guard : une seule instance active à la fois
                const instanceId = Date.now();
                window.__graphInstanceId = instanceId;

                const rawData     = {json_data};
                const container   = document.getElementById('obsidian-graph-canvas-container');
                const canvas      = document.getElementById('obsidian-graph-canvas');
                const tooltip     = document.getElementById('obsidian-graph-tooltip');
                const searchInput = document.getElementById('obsidian-graph-search');

                if (!container || !canvas || !rawData.nodes || rawData.nodes.length === 0) return;

                const ctx = canvas.getContext('2d');
                let dpr    = window.devicePixelRatio || 1;
                let width  = container.clientWidth;
                let height = container.clientHeight;

                function resize() {{
                    dpr    = window.devicePixelRatio || 1;
                    width  = container.clientWidth;
                    height = container.clientHeight;
                    canvas.width  = width  * dpr;
                    canvas.height = height * dpr;
                    canvas.style.width  = width  + 'px';
                    canvas.style.height = height + 'px';
                    ctx.imageSmoothingEnabled = true;
                }}
                resize();

                // ── Nœuds ──────────────────────────────────────────────────────────
                const NODE_RADIUS      = 6;
                const DEFAULT_COLOR    = '#00754A';

                const nodes = rawData.nodes.map((n, i) => {{
                    const angle  = (i / rawData.nodes.length) * Math.PI * 2;
                    const spread = Math.min(width, height) * 0.35 * Math.sqrt(Math.random() * 0.8 + 0.2);
                    return {{
                        ...n,
                        x:  width  / 2 + Math.cos(angle) * spread,
                        y:  height / 2 + Math.sin(angle) * spread,
                        vx: 0, vy: 0,
                        radius: NODE_RADIUS,
                    }};
                }});

                const nodeMap = new Map();
                nodes.forEach(n => nodeMap.set(n.id, n));

                const links = rawData.links
                    .map(l => ({{ source: nodeMap.get(l.source), target: nodeMap.get(l.target), kind: l.kind }}))
                    .filter(l => l.source && l.target);

                // Adjacence pour hover
                const adj = new Map();
                nodes.forEach(n => adj.set(n.id, new Set()));
                links.forEach(l => {{
                    adj.get(l.source.id).add(l.target.id);
                    adj.get(l.target.id).add(l.source.id);
                }});

                // ── État global ────────────────────────────────────────────────────
                let transform       = {{ x: 0, y: 0, k: 1.0 }};
                let isDragging      = false;
                let dragNode        = null;
                let startPointer    = {{ x: 0, y: 0 }};
                let didMove         = false;
                let hoveredNode     = null;
                let searchQuery     = '';
                let physicsRunning  = true;
                let colorByTag      = false;   // false = uniforme, true = par tags
                let activeTagFilter = null;    // tag sélectionné dans la légende
                let animId          = null;

                function nodeColor(n) {{
                    return colorByTag ? (n.color || DEFAULT_COLOR) : DEFAULT_COLOR;
                }}

                // ── Helpers pointer ────────────────────────────────────────────────
                function getPointerPos(e) {{
                    const rect    = canvas.getBoundingClientRect();
                    const clientX = e.touches ? e.touches[0].clientX : e.clientX;
                    const clientY = e.touches ? e.touches[0].clientY : e.clientY;
                    return {{ x: clientX - rect.left, y: clientY - rect.top }};
                }}
                function toWorld(sp) {{
                    return {{ x: (sp.x - transform.x) / transform.k, y: (sp.y - transform.y) / transform.k }};
                }}
                function findNodeAt(wp) {{
                    for (let i = nodes.length - 1; i >= 0; i--) {{
                        const n = nodes[i], dx = n.x - wp.x, dy = n.y - wp.y;
                        if (dx * dx + dy * dy <= (n.radius + 6) * (n.radius + 6)) return n;
                    }}
                    return null;
                }}

                // ── Physique souple ────────────────────────────────────────────────
                function stepPhysics() {{
                    if (!physicsRunning) return;

                    const kRepel     = 1800;
                    const kSpring    = 0.022;
                    const naturalLen = 80;
                    const kCenter    = 0.005;
                    const damping    = 0.92;

                    for (let i = 0; i < nodes.length; i++) {{
                        const na = nodes[i];
                        for (let j = i + 1; j < nodes.length; j++) {{
                            const nb = nodes[j];
                            let dx = nb.x - na.x, dy = nb.y - na.y;
                            let distSq = Math.max(1, dx * dx + dy * dy);
                            const dist = Math.sqrt(distSq);
                            if (dist < 400) {{
                                const f = kRepel / (distSq + 150);
                                na.vx -= (dx / dist) * f;  na.vy -= (dy / dist) * f;
                                nb.vx += (dx / dist) * f;  nb.vy += (dy / dist) * f;
                            }}
                        }}
                    }}

                    for (let i = 0; i < links.length; i++) {{
                        const lk  = links[i];
                        const dx  = lk.target.x - lk.source.x;
                        const dy  = lk.target.y - lk.source.y;
                        const dist = Math.sqrt(dx * dx + dy * dy) || 1;
                        const tLen = lk.kind === 'backlink' ? naturalLen * 0.85 : naturalLen * 1.3;
                        const f   = (dist - tLen) * kSpring;
                        lk.source.vx += (dx / dist) * f;  lk.source.vy += (dy / dist) * f;
                        lk.target.vx -= (dx / dist) * f;  lk.target.vy -= (dy / dist) * f;
                    }}

                    const cx = width / 2, cy = height / 2;
                    let totalKE = 0;
                    for (let i = 0; i < nodes.length; i++) {{
                        const n = nodes[i];
                        if (n === dragNode) continue;
                        n.vx += (cx - n.x) * kCenter;
                        n.vy += (cy - n.y) * kCenter;
                        n.vx *= damping;
                        n.vy *= damping;
                        const spd = Math.sqrt(n.vx * n.vx + n.vy * n.vy);
                        if (spd > 12) {{ n.vx = n.vx / spd * 12; n.vy = n.vy / spd * 12; }}
                        totalKE += n.vx * n.vx + n.vy * n.vy;
                        n.x += n.vx;
                        n.y += n.vy;
                    }}

                    // Dérive douce quand stabilisé (idle)
                    if (totalKE < 0.3) {{
                        const t = performance.now() / 1000;
                        for (let i = 0; i < nodes.length; i++) {{
                            const n = nodes[i];
                            if (n === dragNode) continue;
                            n.vx += Math.sin(t * 0.3 + i * 1.7) * 0.05;
                            n.vy += Math.cos(t * 0.25 + i * 2.3) * 0.05;
                        }}
                    }}
                }}

                // ── Rendu ─────────────────────────────────────────────────────────
                function draw() {{
                    if (window.__graphInstanceId !== instanceId) return;
                    stepPhysics();

                    const isDark = document.documentElement.classList.contains('dark')
                                || document.body.classList.contains('dark');

                    ctx.save();
                    ctx.scale(dpr, dpr);
                    ctx.clearRect(0, 0, width, height);
                    ctx.translate(transform.x, transform.y);
                    ctx.scale(transform.k, transform.k);

                    const neighbors = hoveredNode ? adj.get(hoveredNode.id) : null;

                    // 1. Liens
                    for (let i = 0; i < links.length; i++) {{
                        const lk = links[i];
                        const isHL = hoveredNode && (
                            (lk.source.id === hoveredNode.id && neighbors.has(lk.target.id)) ||
                            (lk.target.id === hoveredNode.id && neighbors.has(lk.source.id))
                        );
                        let la = 1.0;
                        if (activeTagFilter) {{
                            const sm = lk.source.tags && lk.source.tags.includes(activeTagFilter);
                            const tm = lk.target.tags && lk.target.tags.includes(activeTagFilter);
                            la = (sm || tm) ? 0.9 : 0.05;
                        }}
                        ctx.beginPath();
                        ctx.moveTo(lk.source.x, lk.source.y);
                        ctx.lineTo(lk.target.x, lk.target.y);
                        if (isHL) {{
                            ctx.strokeStyle = '#00754A';
                            ctx.lineWidth   = 2.2 / transform.k;
                            ctx.globalAlpha = la * 0.95;
                        }} else if (hoveredNode) {{
                            ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.05)' : 'rgba(0,0,0,0.04)';
                            ctx.lineWidth   = 0.75 / transform.k;
                            ctx.globalAlpha = la * 0.2;
                        }} else {{
                            ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.16)' : 'rgba(0,0,0,0.12)';
                            ctx.lineWidth   = (lk.kind === 'backlink' ? 1.4 : 0.8) / transform.k;
                            ctx.globalAlpha = la * 0.7;
                        }}
                        ctx.stroke();
                    }}

                    // 2. Nœuds
                    for (let i = 0; i < nodes.length; i++) {{
                        const n         = nodes[i];
                        const isHov     = hoveredNode && hoveredNode.id === n.id;
                        const isNeigh   = hoveredNode && neighbors && neighbors.has(n.id);
                        const isMatch   = searchQuery && n.title.toLowerCase().includes(searchQuery.toLowerCase());

                        let alpha = 1.0;
                        if (hoveredNode) alpha = (isHov || isNeigh) ? 1.0 : 0.18;
                        if (activeTagFilter) {{
                            const ht = n.tags && n.tags.includes(activeTagFilter);
                            alpha = ht ? 1.0 : (hoveredNode ? Math.min(alpha, 0.1) : 0.1);
                        }}
                        ctx.globalAlpha = alpha;

                        // Halo
                        if (isHov || isMatch) {{
                            ctx.beginPath();
                            ctx.arc(n.x, n.y, n.radius + (isHov ? 5 : 4) / transform.k, 0, Math.PI * 2);
                            ctx.fillStyle = isMatch ? 'rgba(203,162,88,0.35)' : 'rgba(0,117,74,0.3)';
                            ctx.fill();
                        }}

                        // Disque
                        ctx.beginPath();
                        ctx.arc(n.x, n.y, n.radius, 0, Math.PI * 2);
                        ctx.fillStyle = nodeColor(n);
                        ctx.fill();
                        ctx.lineWidth   = 1.5 / transform.k;
                        ctx.strokeStyle = isDark ? '#172f29' : '#ffffff';
                        ctx.stroke();

                        // Label
                        const showL = isHov || isNeigh || isMatch
                            || (transform.k > 1.2 && n.degree >= 1) || transform.k > 1.8;
                        if (showL) {{
                            const fs = Math.max(10, 12 / transform.k);
                            ctx.font         = `600 ${{fs}}px 'Plus Jakarta Sans', system-ui, sans-serif`;
                            ctx.textAlign    = 'center';
                            ctx.textBaseline = 'top';
                            const ty = n.y + n.radius + 3 / transform.k;
                            const tw = ctx.measureText(n.title).width;
                            const p  = 2 / transform.k;
                            ctx.globalAlpha = alpha * 0.88;
                            ctx.fillStyle   = isDark ? 'rgba(15,28,25,0.85)' : 'rgba(255,255,255,0.9)';
                            ctx.fillRect(n.x - tw / 2 - p, ty - p, tw + p * 2, fs + p * 2);
                            ctx.globalAlpha = alpha;
                            ctx.fillStyle   = isHov
                                ? (isDark ? '#52c41a' : '#006241')
                                : (isDark ? '#e0e0e0' : '#222222');
                            ctx.fillText(n.title, n.x, ty);
                        }}
                    }}

                    ctx.restore();
                    animId = requestAnimationFrame(draw);
                }}

                if (animId) cancelAnimationFrame(animId);
                animId = requestAnimationFrame(draw);

                // ── Interactions ──────────────────────────────────────────────────
                function onPointerDown(e) {{
                    const pos = getPointerPos(e);
                    startPointer = pos; didMove = false;
                    dragNode = findNodeAt(toWorld(pos));
                    isDragging = true;
                    if (dragNode) {{ dragNode.vx = 0; dragNode.vy = 0; }}
                }}
                function onPointerMove(e) {{
                    const pos = getPointerPos(e);
                    const dx = pos.x - startPointer.x, dy = pos.y - startPointer.y;
                    if (Math.abs(dx) > 3 || Math.abs(dy) > 3) didMove = true;
                    if (isDragging) {{
                        if (dragNode) {{
                            const wp = toWorld(pos);
                            dragNode.x = wp.x; dragNode.y = wp.y;
                            dragNode.vx = 0; dragNode.vy = 0;
                        }} else {{
                            transform.x += dx; transform.y += dy;
                            startPointer = pos;
                        }}
                    }} else {{
                        const node = findNodeAt(toWorld(pos));
                        if (node !== hoveredNode) {{
                            hoveredNode = node;
                            if (node && tooltip) {{
                                const pills = (node.tags || [])
                                    .filter(t => !['todo','liens','index'].includes(t))
                                    .map(t => `<span class="graph-tooltip-tag">#${{t}}</span>`)
                                    .join('');
                                tooltip.innerHTML = `
                                    <div class="graph-tooltip-title">${{node.title}}</div>
                                    <div class="graph-tooltip-tags">${{pills}}</div>
                                    <div class="graph-tooltip-meta">
                                        <span style="color:var(--text-soft);font-size:.6875rem;">
                                            ${{node.degree}} connexion${{node.degree > 1 ? 's' : ''}}
                                        </span>
                                    </div>
                                    <div class="graph-tooltip-action">Ouvrir la note →</div>
                                `;
                                tooltip.style.left = Math.min(width - 240, Math.max(10, pos.x + 12)) + 'px';
                                tooltip.style.top  = Math.min(height - 130, Math.max(10, pos.y + 12)) + 'px';
                                tooltip.classList.add('visible');
                                canvas.style.cursor = 'pointer';
                            }} else if (tooltip) {{
                                tooltip.classList.remove('visible');
                                canvas.style.cursor = 'grab';
                            }}
                        }}
                    }}
                }}
                function onPointerUp() {{
                    if (!didMove && dragNode) {{
                        const base = window.location.pathname.startsWith('/portfolio') ? '/portfolio' : '';
                        window.location.assign(base + '/notes/' + dragNode.id);
                    }}
                    isDragging = false; dragNode = null;
                }}
                function onWheel(e) {{
                    e.preventDefault();
                    const pos  = getPointerPos(e);
                    const fac  = e.deltaY < 0 ? 1.12 : 0.89;
                    const newK = Math.max(0.35, Math.min(3.5, transform.k * fac));
                    transform.x = pos.x - (pos.x - transform.x) * (newK / transform.k);
                    transform.y = pos.y - (pos.y - transform.y) * (newK / transform.k);
                    transform.k = newK;
                }}

                canvas.addEventListener('mousedown', onPointerDown);
                window.addEventListener('mousemove', onPointerMove);
                window.addEventListener('mouseup',   onPointerUp);
                canvas.addEventListener('wheel', onWheel, {{ passive: false }});
                canvas.addEventListener('touchstart', onPointerDown, {{ passive: false }});
                window.addEventListener('touchmove',  onPointerMove, {{ passive: false }});
                window.addEventListener('touchend',   onPointerUp);

                if (searchInput) {{
                    searchInput.oninput = e => {{ searchQuery = e.target.value.trim(); }};
                }}

                // ── API globale ────────────────────────────────────────────────────
                window.obsidianGraphZoomIn  = () => {{ transform.k = Math.min(3.5, transform.k * 1.25); }};
                window.obsidianGraphZoomOut = () => {{ transform.k = Math.max(0.35, transform.k / 1.25); }};
                window.obsidianGraphReset   = () => {{ transform = {{ x: 0, y: 0, k: 1.0 }}; }};

                window.obsidianGraphTogglePhysics = btn => {{
                    physicsRunning = !physicsRunning;
                    if (btn) btn.setAttribute('data-active', physicsRunning ? 'false' : 'true');
                }};

                // Toggle coloration par tags
                window.obsidianGraphToggleColor = btn => {{
                    colorByTag = !colorByTag;
                    if (btn) btn.setAttribute('data-active', colorByTag ? 'true' : 'false');
                }};

                // Filtre par tag — appelé depuis les items de légende
                // Le tag est passé directement en argument (pas via dataset)
                window.obsidianGraphFilterTag = tag => {{
                    activeTagFilter = (activeTagFilter === tag) ? null : tag;
                    document.querySelectorAll('[data-graph-tag]').forEach(el => {{
                        el.setAttribute('data-active', el.getAttribute('data-graph-tag') === activeTagFilter ? 'true' : 'false');
                    }});
                }};

                if (window.ResizeObserver) {{
                    new ResizeObserver(() => resize()).observe(container);
                }} else {{
                    window.addEventListener('resize', resize);
                }}
            }})();
            "###
        );
        let _ = document::eval(&script);
    }));

    rsx! {
        div { class: "obsidian-graph-wrapper",

            // ── Barre d'outils ──────────────────────────────────────────────────
            div { class: "graph-top-bar",
                div { class: "graph-stats",
                    span { class: "graph-stat-pill",
                        span { class: "graph-stat-dot" }
                        span { "{nodes_count} " {tr(l, "notes", "notes")} }
                    }
                    span { class: "graph-stat-pill",
                        span { class: "graph-stat-line" }
                        span { "{links_count} " {tr(l, "liens", "links")} }
                    }
                }

                div { class: "graph-controls",
                    // Recherche
                    div { class: "graph-search-box",
                        input {
                            r#type: "text",
                            id: "obsidian-graph-search",
                            class: "graph-search-input",
                            placeholder: tr(l, "Rechercher...", "Search..."),
                        }
                    }

                    // Zoom +
                    button {
                        r#type: "button",
                        class: "graph-control-btn graph-control-btn--icon",
                        title: tr(l, "Zoomer", "Zoom in"),
                        onclick: move |_| { let _ = document::eval("window.obsidianGraphZoomIn && window.obsidianGraphZoomIn();"); },
                        "+"
                    }
                    // Zoom −
                    button {
                        r#type: "button",
                        class: "graph-control-btn graph-control-btn--icon",
                        title: tr(l, "Dézoomer", "Zoom out"),
                        onclick: move |_| { let _ = document::eval("window.obsidianGraphZoomOut && window.obsidianGraphZoomOut();"); },
                        "−"
                    }
                    // Centrer
                    button {
                        r#type: "button",
                        class: "graph-control-btn graph-control-btn--wide",
                        title: tr(l, "Recentrer la vue", "Reset view"),
                        onclick: move |_| { let _ = document::eval("window.obsidianGraphReset && window.obsidianGraphReset();"); },
                        // Icône SVG cible + texte
                        svg {
                            xmlns: "http://www.w3.org/2000/svg",
                            width: "13", height: "13",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            circle { cx: "12", cy: "12", r: "10" }
                            circle { cx: "12", cy: "12", r: "3" }
                            line { x1: "12", y1: "2",  x2: "12", y2: "5"  }
                            line { x1: "12", y1: "19", x2: "12", y2: "22" }
                            line { x1: "2",  y1: "12", x2: "5",  y2: "12" }
                            line { x1: "19", y1: "12", x2: "22", y2: "12" }
                        }
                        {tr(l, "centrer", "center")}
                    }
                    // Tags (couleur)
                    button {
                        r#type: "button",
                        class: "graph-control-btn graph-control-btn--wide",
                        id: "obsidian-graph-color-btn",
                        "data-active": "false",
                        title: tr(l, "Activer la coloration par tags", "Toggle tag coloring"),
                        onclick: move |_| {
                            let _ = document::eval(
                                "window.obsidianGraphToggleColor && window.obsidianGraphToggleColor(document.getElementById('obsidian-graph-color-btn'));"
                            );
                        },
                        svg {
                            xmlns: "http://www.w3.org/2000/svg",
                            width: "13", height: "13",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            path { d: "M20.59 13.41l-7.17 7.17a2 2 0 0 1-2.83 0L2 12V2h10l8.59 8.59a2 2 0 0 1 0 2.82z" }
                            line { x1: "7", y1: "7", x2: "7.01", y2: "7" }
                        }
                        {tr(l, "tags", "tags")}
                    }
                    // Physique pause/play
                    button {
                        r#type: "button",
                        class: "graph-control-btn graph-control-btn--icon",
                        id: "obsidian-graph-physics-btn",
                        "data-active": "false",
                        title: tr(l, "Pause physique", "Pause physics"),
                        onclick: move |_| {
                            let _ = document::eval(
                                "window.obsidianGraphTogglePhysics && window.obsidianGraphTogglePhysics(document.getElementById('obsidian-graph-physics-btn'));"
                            );
                        },
                        "⏸"
                    }
                }
            }

            // ── Canvas ──────────────────────────────────────────────────────────
            div {
                id: "obsidian-graph-canvas-container",
                class: "graph-viewport-container",
                canvas { id: "obsidian-graph-canvas", class: "graph-canvas" }
                div { id: "obsidian-graph-tooltip", class: "graph-tooltip" }
            }

            // ── Légende tags (toujours visible, filtre indépendant de la couleur)
            div { class: "graph-legend-bar",
                for tc in &tag_colors {
                    {
                        let tag_val    = tc.tag.clone();
                        let tag_label  = tc.tag.clone();
                        let dot_color  = tc.color.clone();
                        rsx! {
                            button {
                                r#type: "button",
                                class: "graph-legend-item",
                                "data-graph-tag": "{tag_val}",
                                "data-active": "false",
                                title: tr(l, "Filtrer par tag", "Filter by tag"),
                                onclick: move |_| {
                                    let js = format!(
                                        "window.obsidianGraphFilterTag && window.obsidianGraphFilterTag('{}');",
                                        tag_val
                                    );
                                    let _ = document::eval(&js);
                                },
                                span {
                                    class: "graph-legend-dot",
                                    style: "background-color: {dot_color};",
                                }
                                span { "#{tag_label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
