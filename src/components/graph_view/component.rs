use dioxus::prelude::*;
use crate::content::VaultIndex;
use crate::i18n::{tr, Language};
use super::model::{generate_graph_data, GraphData, TagColor};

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
                // Instance unique pour éviter les conflits multi-montage
                const instanceId = Date.now();
                window.__graphInstanceId = instanceId;

                const rawData = {json_data};
                const container = document.getElementById('obsidian-graph-canvas-container');
                const canvas   = document.getElementById('obsidian-graph-canvas');
                const tooltip  = document.getElementById('obsidian-graph-tooltip');
                const searchInput = document.getElementById('obsidian-graph-search');

                if (!container || !canvas || !rawData.nodes || rawData.nodes.length === 0) return;

                const ctx = canvas.getContext('2d');
                let dpr = window.devicePixelRatio || 1;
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

                // ── Nœuds et liens ───────────────────────────────────────────────────
                const NODE_RADIUS = 6;

                const nodes = rawData.nodes.map((n, i) => {{
                    const angle  = (i / rawData.nodes.length) * Math.PI * 2;
                    const spread = Math.min(width, height) * 0.35 * Math.sqrt(Math.random() * 0.8 + 0.2);
                    return {{
                        ...n,
                        x:  width  / 2 + Math.cos(angle) * spread,
                        y:  height / 2 + Math.sin(angle) * spread,
                        vx: 0,
                        vy: 0,
                        radius: NODE_RADIUS,
                    }};
                }});

                const nodeMap = new Map();
                nodes.forEach(n => nodeMap.set(n.id, n));

                const links = rawData.links.map(l => ({{
                    source: nodeMap.get(l.source),
                    target: nodeMap.get(l.target),
                    kind:   l.kind
                }})).filter(l => l.source && l.target);

                // Adjacence pour hover rapide
                const adj = new Map();
                nodes.forEach(n => adj.set(n.id, new Set()));
                links.forEach(l => {{
                    adj.get(l.source.id).add(l.target.id);
                    adj.get(l.target.id).add(l.source.id);
                }});

                // ── État global ───────────────────────────────────────────────────────
                let transform      = {{ x: 0, y: 0, k: 1.0 }};
                let isDragging     = false;
                let dragNode       = null;
                let startPointer   = {{ x: 0, y: 0 }};
                let didMove        = false;
                let hoveredNode    = null;
                let searchQuery    = '';
                let physicsRunning = true;
                let activeTagFilter = null;   // tag sélectionné dans la légende
                let animId         = null;

                // ── Helpers pointer ───────────────────────────────────────────────────
                function getPointerPos(e) {{
                    const rect = canvas.getBoundingClientRect();
                    const clientX = e.touches ? e.touches[0].clientX : e.clientX;
                    const clientY = e.touches ? e.touches[0].clientY : e.clientY;
                    return {{ x: clientX - rect.left, y: clientY - rect.top }};
                }}
                function toWorld(sp) {{
                    return {{
                        x: (sp.x - transform.x) / transform.k,
                        y: (sp.y - transform.y) / transform.k,
                    }};
                }}
                function findNodeAt(wp) {{
                    for (let i = nodes.length - 1; i >= 0; i--) {{
                        const n = nodes[i];
                        const dx = n.x - wp.x, dy = n.y - wp.y;
                        if (dx * dx + dy * dy <= (n.radius + 6) * (n.radius + 6)) return n;
                    }}
                    return null;
                }}

                // ── Physique ──────────────────────────────────────────────────────────
                function stepPhysics() {{
                    if (!physicsRunning) return;

                    const kRepel    = 2400;
                    const kSpring   = 0.035;
                    const naturalLen = 65;
                    const kCenter   = 0.008;
                    const damping   = 0.86;

                    // Répulsion Coulomb
                    for (let i = 0; i < nodes.length; i++) {{
                        const na = nodes[i];
                        for (let j = i + 1; j < nodes.length; j++) {{
                            const nb = nodes[j];
                            let dx = nb.x - na.x, dy = nb.y - na.y;
                            let distSq = dx * dx + dy * dy;
                            if (distSq < 1) distSq = 1;
                            const dist = Math.sqrt(distSq);
                            if (dist < 350) {{
                                const f  = kRepel / (distSq + 120);
                                const fx = (dx / dist) * f;
                                const fy = (dy / dist) * f;
                                na.vx -= fx; na.vy -= fy;
                                nb.vx += fx; nb.vy += fy;
                            }}
                        }}
                    }}

                    // Ressorts Hooke
                    for (let i = 0; i < links.length; i++) {{
                        const lk  = links[i];
                        const dx  = lk.target.x - lk.source.x;
                        const dy  = lk.target.y - lk.source.y;
                        const dist = Math.sqrt(dx * dx + dy * dy) || 1;
                        const tLen = lk.kind === 'backlink' ? naturalLen * 0.85 : naturalLen * 1.3;
                        const f   = (dist - tLen) * kSpring;
                        const fx  = (dx / dist) * f;
                        const fy  = (dy / dist) * f;
                        lk.source.vx += fx; lk.source.vy += fy;
                        lk.target.vx -= fx; lk.target.vy -= fy;
                    }}

                    // Gravité vers le centre + intégration vitesse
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
                        if (spd > 15) {{ n.vx = (n.vx / spd) * 15; n.vy = (n.vy / spd) * 15; }}
                        totalKE += n.vx * n.vx + n.vy * n.vy;
                        n.x += n.vx;
                        n.y += n.vy;
                    }}

                    // Animation douce quand le graphe est stabilisé (like Obsidian idle)
                    if (totalKE < 0.5) {{
                        const t = performance.now() / 1000;
                        for (let i = 0; i < nodes.length; i++) {{
                            const n = nodes[i];
                            if (n === dragNode) continue;
                            n.vx += Math.sin(t * 0.4 + i * 1.7) * 0.07;
                            n.vy += Math.cos(t * 0.3 + i * 2.3) * 0.07;
                        }}
                    }}
                }}

                // ── Rendu ─────────────────────────────────────────────────────────────
                function draw() {{
                    // Abandon si une autre instance a pris le relais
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

                    // ── 1. Liens ─────────────────────────────────────────────────────
                    ctx.globalAlpha = 1.0;
                    for (let i = 0; i < links.length; i++) {{
                        const lk = links[i];
                        const isHighlight = hoveredNode && (
                            (lk.source.id === hoveredNode.id && neighbors.has(lk.target.id)) ||
                            (lk.target.id === hoveredNode.id && neighbors.has(lk.source.id))
                        );

                        // Filtre par tag actif : atténuer les liens dont aucun nœud n'a le tag
                        let linkAlpha = 1.0;
                        if (activeTagFilter) {{
                            const srcMatch = lk.source.tags && lk.source.tags.includes(activeTagFilter);
                            const tgtMatch = lk.target.tags && lk.target.tags.includes(activeTagFilter);
                            linkAlpha = (srcMatch || tgtMatch) ? 0.9 : 0.06;
                        }}

                        ctx.beginPath();
                        ctx.moveTo(lk.source.x, lk.source.y);
                        ctx.lineTo(lk.target.x, lk.target.y);

                        if (isHighlight) {{
                            ctx.strokeStyle = '#00754A';
                            ctx.lineWidth   = 2.2 / transform.k;
                            ctx.globalAlpha = linkAlpha * 0.95;
                        }} else if (hoveredNode) {{
                            ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.05)' : 'rgba(0,0,0,0.04)';
                            ctx.lineWidth   = 0.75 / transform.k;
                            ctx.globalAlpha = linkAlpha * 0.2;
                        }} else {{
                            ctx.strokeStyle = isDark ? 'rgba(255,255,255,0.16)' : 'rgba(0,0,0,0.12)';
                            ctx.lineWidth   = (lk.kind === 'backlink' ? 1.4 : 0.8) / transform.k;
                            ctx.globalAlpha = linkAlpha * 0.7;
                        }}
                        ctx.stroke();
                    }}

                    // ── 2. Nœuds ─────────────────────────────────────────────────────
                    for (let i = 0; i < nodes.length; i++) {{
                        const n          = nodes[i];
                        const isHovered  = hoveredNode && hoveredNode.id === n.id;
                        const isNeighbor = hoveredNode && neighbors && neighbors.has(n.id);
                        const isMatch    = searchQuery && n.title.toLowerCase().includes(searchQuery.toLowerCase());

                        // Alpha selon hover / filtre tag
                        let alpha = 1.0;
                        if (hoveredNode) {{
                            alpha = (isHovered || isNeighbor) ? 1.0 : 0.18;
                        }}
                        if (activeTagFilter) {{
                            const hasTag = n.tags && n.tags.includes(activeTagFilter);
                            alpha = hasTag ? 1.0 : (hoveredNode ? Math.min(alpha, 0.12) : 0.12);
                        }}
                        ctx.globalAlpha = alpha;

                        // Halo hover / recherche
                        if (isHovered || isMatch) {{
                            ctx.beginPath();
                            ctx.arc(n.x, n.y, n.radius + (isHovered ? 5 : 4) / transform.k, 0, Math.PI * 2);
                            ctx.fillStyle = isMatch ? 'rgba(203,162,88,0.35)' : 'rgba(0,117,74,0.3)';
                            ctx.fill();
                        }}

                        // Cercle du nœud (taille fixe)
                        ctx.beginPath();
                        ctx.arc(n.x, n.y, n.radius, 0, Math.PI * 2);
                        ctx.fillStyle = n.color || '#00754A';
                        ctx.fill();

                        ctx.globalAlpha = alpha;
                        ctx.lineWidth   = 1.5 / transform.k;
                        ctx.strokeStyle = isDark ? '#172f29' : '#ffffff';
                        ctx.stroke();

                        // Label
                        const showLabel = isHovered || isNeighbor || isMatch
                            || (transform.k > 1.2 && n.degree >= 1) || transform.k > 1.8;
                        if (showLabel) {{
                            const fontSize = Math.max(10, 12 / transform.k);
                            ctx.font      = `600 ${{fontSize}}px 'Plus Jakarta Sans', system-ui, sans-serif`;
                            ctx.textAlign = 'center';
                            ctx.textBaseline = 'top';

                            const textY   = n.y + n.radius + 3 / transform.k;
                            const metrics = ctx.measureText(n.title);
                            const pad     = 2 / transform.k;

                            // Fond du label
                            ctx.globalAlpha = alpha * 0.88;
                            ctx.fillStyle   = isDark ? 'rgba(15,28,25,0.85)' : 'rgba(255,255,255,0.9)';
                            ctx.fillRect(
                                n.x - metrics.width / 2 - pad,
                                textY - pad,
                                metrics.width + pad * 2,
                                fontSize + pad * 2
                            );

                            // Texte du label
                            ctx.globalAlpha = alpha;
                            ctx.fillStyle   = isHovered
                                ? (isDark ? '#52c41a' : '#006241')
                                : (isDark ? '#e0e0e0' : '#222222');
                            ctx.fillText(n.title, n.x, textY);
                        }}
                    }}

                    ctx.restore();
                    animId = requestAnimationFrame(draw);
                }}

                // Lancer la boucle (annuler toute précédente)
                if (animId) cancelAnimationFrame(animId);
                animId = requestAnimationFrame(draw);

                // ── Interactions ──────────────────────────────────────────────────────
                function onPointerDown(e) {{
                    const pos = getPointerPos(e);
                    startPointer = pos;
                    didMove  = false;
                    dragNode = findNodeAt(toWorld(pos));
                    isDragging = true;
                    if (dragNode) {{ dragNode.vx = 0; dragNode.vy = 0; }}
                }}

                function onPointerMove(e) {{
                    const pos = getPointerPos(e);
                    const dx  = pos.x - startPointer.x;
                    const dy  = pos.y - startPointer.y;
                    if (Math.abs(dx) > 3 || Math.abs(dy) > 3) didMove = true;

                    if (isDragging) {{
                        if (dragNode) {{
                            const wp = toWorld(pos);
                            dragNode.x = wp.x; dragNode.y = wp.y;
                            dragNode.vx = 0;   dragNode.vy = 0;
                        }} else {{
                            transform.x += dx; transform.y += dy;
                            startPointer = pos;
                        }}
                    }} else {{
                        const node = findNodeAt(toWorld(pos));
                        if (node !== hoveredNode) {{
                            hoveredNode = node;
                            if (node && tooltip) {{
                                // Construire pills de tags
                                const tagPills = (node.tags || [])
                                    .filter(t => !['todo','liens','index'].includes(t))
                                    .map(t => `<span class="graph-tooltip-tag">#${{t}}</span>`)
                                    .join(' ');
                                tooltip.innerHTML = `
                                    <div class="graph-tooltip-title">${{node.title}}</div>
                                    <div class="graph-tooltip-tags">${{tagPills}}</div>
                                    <div class="graph-tooltip-meta">
                                        <span style="color:var(--text-soft);font-size:0.6875rem;">
                                            ${{node.degree}} connexion${{node.degree > 1 ? 's' : ''}}
                                        </span>
                                    </div>
                                    <div class="graph-tooltip-action">Ouvrir la note →</div>
                                `;
                                tooltip.style.left = Math.min(width - 240, Math.max(10, pos.x + 12)) + 'px';
                                tooltip.style.top  = Math.min(height - 120, Math.max(10, pos.y + 12)) + 'px';
                                tooltip.classList.add('visible');
                                canvas.style.cursor = 'pointer';
                            }} else if (tooltip) {{
                                tooltip.classList.remove('visible');
                                canvas.style.cursor = 'grab';
                            }}
                        }}
                    }}
                }}

                function onPointerUp(e) {{
                    if (!didMove && dragNode) {{
                        const base = window.location.pathname.startsWith('/portfolio') ? '/portfolio' : '';
                        window.location.assign(base + '/notes/' + dragNode.id);
                    }}
                    isDragging = false;
                    dragNode   = null;
                }}

                function onWheel(e) {{
                    e.preventDefault();
                    const pos       = getPointerPos(e);
                    const factor    = e.deltaY < 0 ? 1.12 : 0.89;
                    const newK      = Math.max(0.35, Math.min(3.5, transform.k * factor));
                    transform.x     = pos.x - (pos.x - transform.x) * (newK / transform.k);
                    transform.y     = pos.y - (pos.y - transform.y) * (newK / transform.k);
                    transform.k     = newK;
                }}

                canvas.addEventListener('mousedown', onPointerDown);
                window.addEventListener('mousemove', onPointerMove);
                window.addEventListener('mouseup',   onPointerUp);
                canvas.addEventListener('wheel', onWheel, {{ passive: false }});
                canvas.addEventListener('touchstart', onPointerDown, {{ passive: false }});
                window.addEventListener('touchmove',  onPointerMove, {{ passive: false }});
                window.addEventListener('touchend',   onPointerUp);

                // Search
                if (searchInput) {{
                    searchInput.oninput = (e) => {{ searchQuery = e.target.value.trim(); }};
                }}

                // Contrôles exposés globalement
                window.obsidianGraphZoomIn      = () => {{ transform.k = Math.min(3.5, transform.k * 1.25); }};
                window.obsidianGraphZoomOut     = () => {{ transform.k = Math.max(0.35, transform.k / 1.25); }};
                window.obsidianGraphReset       = () => {{ transform = {{ x: 0, y: 0, k: 1.0 }}; }};
                window.obsidianGraphTogglePhysics = (btn) => {{
                    physicsRunning = !physicsRunning;
                    if (btn) btn.textContent = physicsRunning ? '⏸' : '▶';
                }};
                // Filtre par tag (appelé depuis la légende RSX)
                window.obsidianGraphFilterTag = (tag) => {{
                    activeTagFilter = (activeTagFilter === tag) ? null : tag;
                    // Synchroniser l'état visuel des boutons légende
                    document.querySelectorAll('.graph-legend-item').forEach(el => {{
                        el.classList.toggle('active', el.dataset.tag === activeTagFilter);
                    }});
                }};

                // Resize observer (plus fiable que window.resize seul)
                if (window.ResizeObserver) {{
                    const ro = new ResizeObserver(() => resize());
                    ro.observe(container);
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
            // ── Barre d'outils supérieure ───────────────────────────────────────
            div { class: "graph-top-bar",
                div { class: "graph-stats",
                    span { class: "graph-stat-pill",
                        span { "●" }
                        span { "{nodes_count} " {tr(l, "notes", "notes")} }
                    }
                    span { class: "graph-stat-pill",
                        span { "—" }
                        span { "{links_count} " {tr(l, "liens", "links")} }
                    }
                }

                div { class: "graph-controls",
                    div { class: "graph-search-box",
                        input {
                            r#type: "text",
                            id: "obsidian-graph-search",
                            class: "graph-search-input",
                            placeholder: {tr(l, "Rechercher...", "Search...")},
                        }
                    }

                    button {
                        r#type: "button",
                        class: "graph-control-btn",
                        title: {tr(l, "Zoomer (+)", "Zoom in (+)")},
                        onclick: move |_| {
                            let _ = document::eval("window.obsidianGraphZoomIn && window.obsidianGraphZoomIn();");
                        },
                        "+"
                    }
                    button {
                        r#type: "button",
                        class: "graph-control-btn",
                        title: {tr(l, "Dézoomer (-)", "Zoom out (-)")},
                        onclick: move |_| {
                            let _ = document::eval("window.obsidianGraphZoomOut && window.obsidianGraphZoomOut();");
                        },
                        "-"
                    }
                    button {
                        r#type: "button",
                        class: "graph-control-btn",
                        title: {tr(l, "Recentrer la vue", "Reset view")},
                        onclick: move |_| {
                            let _ = document::eval("window.obsidianGraphReset && window.obsidianGraphReset();");
                        },
                        "🎯"
                    }
                    button {
                        r#type: "button",
                        class: "graph-control-btn",
                        id: "obsidian-graph-physics-btn",
                        title: {tr(l, "Pause / Reprendre la physique", "Pause / Resume physics")},
                        onclick: move |_| {
                            let _ = document::eval("window.obsidianGraphTogglePhysics && window.obsidianGraphTogglePhysics(document.getElementById('obsidian-graph-physics-btn'));");
                        },
                        "⏸"
                    }
                }
            }

            // ── Zone Canvas ─────────────────────────────────────────────────────
            div {
                id: "obsidian-graph-canvas-container",
                class: "graph-viewport-container",

                canvas {
                    id: "obsidian-graph-canvas",
                    class: "graph-canvas",
                }

                div {
                    id: "obsidian-graph-tooltip",
                    class: "graph-tooltip",
                }
            }

            // ── Légende dynamique par tags ───────────────────────────────────────
            div { class: "graph-legend-bar",
                for tc in &tag_colors {
                    {
                        let tag_js = tc.tag.clone();
                        let tag_display = tc.tag.clone();
                        let color = tc.color.clone();
                        rsx! {
                            div {
                                class: "graph-legend-item",
                                "data-tag": "{tag_js}",
                                title: {tr(l, "Filtrer par tag", "Filter by tag")},
                                onclick: move |_| {
                                    let js = format!(
                                        "window.obsidianGraphFilterTag && window.obsidianGraphFilterTag('{}');",
                                        tag_js
                                    );
                                    let _ = document::eval(&js);
                                },
                                span {
                                    class: "graph-legend-dot",
                                    style: "background-color: {color};",
                                }
                                span { "#{tag_display}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
