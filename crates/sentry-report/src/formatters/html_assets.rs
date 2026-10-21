//! CSS and JavaScript assets for Sentry HTML5 Executive Dossier.

pub const SENTRY_HTML_CSS: &str = r#"
            :root {
                --bg-primary: #0a0c10;
                --bg-card: #12161f;
                --bg-card-hover: #171c28;
                --bg-drawer: #0d1117;
                --border-color: #21262d;
                --border-highlight: #30363d;
                --border-focus: #388bfd;
                --text-primary: #e6edf3;
                --text-secondary: #8b949e;
                --text-muted: #6e7681;
                --accent-blue: #58a6ff;
                --accent-green: #238636;
                --accent-amber: #d29922;
                --accent-red: #f85149;
                --accent-purple: #bc8cff;
                --accent-cyan: #39c5bb;
                --font-mono: 'SFMono-Regular', Consolas, 'Liberation Mono', Menlo, Courier, monospace;
                --font-sans: -apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif;
            }
            * { box-sizing: border-box; margin: 0; padding: 0; }
            body { background: var(--bg-primary); color: var(--text-primary); font-family: var(--font-sans); line-height: 1.5; padding: 32px 20px; }
            .container { max-width: 1280px; margin: 0 auto; }
            
            .header-banner { background: var(--bg-card); border: 1px solid var(--border-color); border-radius: 12px; padding: 28px; margin-bottom: 24px; display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 16px; border-left: 6px solid var(--accent-blue); box-shadow: 0 4px 20px rgba(0,0,0,0.4); }
            .header-title h1 { font-size: 24px; font-weight: 700; color: #fff; letter-spacing: -0.5px; display: flex; align-items: center; gap: 10px; }
            .header-title p { color: var(--text-secondary); font-size: 13px; margin-top: 6px; }
            
            .badge { display: inline-flex; align-items: center; padding: 5px 12px; border-radius: 20px; font-size: 12px; font-weight: 600; font-family: var(--font-mono); letter-spacing: 0.5px; }
            .badge-success { background: rgba(35, 134, 54, 0.2); color: #3fb950; border: 1px solid rgba(35, 134, 54, 0.4); }
            .badge-warning { background: rgba(210, 153, 34, 0.2); color: #e3b341; border: 1px solid rgba(210, 153, 34, 0.4); }
            .badge-danger { background: rgba(248, 81, 73, 0.2); color: #f85149; border: 1px solid rgba(248, 81, 73, 0.4); }
            .badge-info { background: rgba(88, 166, 255, 0.2); color: #58a6ff; border: 1px solid rgba(88, 166, 255, 0.4); }
            .badge-purple { background: rgba(188, 140, 255, 0.2); color: #bc8cff; border: 1px solid rgba(188, 140, 255, 0.4); }
            .badge-cyan { background: rgba(57, 197, 187, 0.2); color: #39c5bb; border: 1px solid rgba(57, 197, 187, 0.4); }
            
            .grid-overview { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 16px; margin-bottom: 24px; }
            .card-stat { background: var(--bg-card); border: 1px solid var(--border-color); border-radius: 10px; padding: 20px; box-shadow: 0 2px 10px rgba(0,0,0,0.2); }
            .card-stat .label { font-size: 11px; font-weight: 700; text-transform: uppercase; color: var(--text-muted); letter-spacing: 0.5px; }
            .card-stat .value { font-size: 24px; font-weight: 700; color: #fff; margin-top: 6px; font-family: var(--font-mono); }
            .card-stat .subtext { font-size: 12px; color: var(--text-secondary); margin-top: 4px; }

            .card-section { background: var(--bg-card); border: 1px solid var(--border-color); border-radius: 12px; padding: 24px; margin-bottom: 24px; box-shadow: 0 4px 16px rgba(0,0,0,0.3); }
            .card-section h2 { font-size: 17px; font-weight: 600; color: #fff; margin-bottom: 16px; display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border-color); padding-bottom: 12px; }
            
            .story-box { background: rgba(88, 166, 255, 0.05); border-left: 4px solid var(--accent-blue); padding: 18px; border-radius: 0 8px 8px 0; margin-bottom: 18px; font-size: 14px; color: #d0d7de; line-height: 1.6; }
            .takeaways-list { list-style: none; display: flex; flex-direction: column; gap: 10px; }
            .takeaways-list li { display: flex; align-items: flex-start; gap: 10px; font-size: 13px; color: var(--text-primary); }
            .takeaways-list li::before { content: "✔"; color: var(--accent-green); font-weight: bold; }

            .chart-row { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 20px; align-items: stretch; }
            .chart-panel { background: rgba(0,0,0,0.3); border: 1px solid var(--border-color); border-radius: 8px; padding: 16px; text-align: center; display: flex; flex-direction: column; justify-content: space-between; }

            .timeline-toolbar { display: flex; flex-wrap: wrap; gap: 12px; justify-content: space-between; align-items: center; margin-bottom: 16px; background: rgba(0,0,0,0.25); padding: 12px 16px; border-radius: 8px; border: 1px solid var(--border-color); }
            .filter-group { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
            .filter-btn { background: #161b22; color: var(--text-secondary); border: 1px solid var(--border-color); padding: 6px 12px; border-radius: 6px; font-size: 12px; font-weight: 600; cursor: pointer; transition: all 0.15s ease; font-family: var(--font-mono); }
            .filter-btn:hover { background: #21262d; color: #fff; border-color: var(--border-highlight); }
            .filter-btn.active { background: var(--accent-blue); color: #fff; border-color: var(--accent-blue); }
            .search-input { background: #0d1117; border: 1px solid var(--border-color); color: #fff; padding: 6px 12px; border-radius: 6px; font-size: 12px; width: 260px; outline: none; transition: border-color 0.15s ease; font-family: var(--font-sans); }
            .search-input:focus { border-color: var(--accent-blue); }
            
            .btn-action { background: #21262d; color: var(--text-primary); border: 1px solid var(--border-color); padding: 5px 10px; border-radius: 5px; font-size: 11px; cursor: pointer; font-family: var(--font-mono); transition: all 0.15s ease; display: inline-flex; align-items: center; gap: 5px; }
            .btn-action:hover { background: #30363d; color: #fff; }

            .table-container { overflow-x: auto; margin-top: 8px; border-radius: 8px; border: 1px solid var(--border-color); }
            table { width: 100%; border-collapse: collapse; font-size: 13px; text-align: left; }
            th { background: #161b22; color: var(--text-muted); font-weight: 600; text-transform: uppercase; font-size: 11px; padding: 12px; border-bottom: 1px solid var(--border-color); user-select: none; }
            td { padding: 12px; border-bottom: 1px solid var(--border-color); color: var(--text-primary); }
            
            tr.event-row { cursor: pointer; transition: background 0.12s ease; }
            tr.event-row:hover { background: var(--bg-card-hover) !important; }
            tr.event-row.row-expanded { background: #151c28 !important; border-bottom: none; }
            tr.event-row.row-expanded td { border-bottom: none; }
            
            tr.sev-alert td:first-child { border-left: 3px solid var(--accent-red); }
            tr.sev-security td:first-child { border-left: 3px solid var(--accent-purple); }
            tr.sev-warn td:first-child { border-left: 3px solid var(--accent-amber); }
            tr.sev-info td:first-child { border-left: 3px solid transparent; }

            .toggle-icon { display: inline-block; width: 12px; font-size: 10px; color: var(--accent-blue); margin-right: 4px; transition: transform 0.15s ease; }
            .font-mono { font-family: var(--font-mono); }
            .hash-pill { font-family: var(--font-mono); font-size: 11px; background: rgba(255,255,255,0.05); padding: 2px 6px; border-radius: 4px; color: var(--accent-blue); border: 1px solid rgba(255,255,255,0.08); }

            tr.drawer-row td { background: var(--bg-drawer); padding: 0; border-bottom: 2px solid var(--border-color); }
            .forensic-drawer-content { padding: 20px 24px; display: flex; flex-direction: column; gap: 18px; border-top: 1px dashed var(--border-color); }
            
            .drawer-top-bar { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 10px; border-bottom: 1px solid var(--border-color); padding-bottom: 12px; }
            .drawer-title-box { display: flex; align-items: center; gap: 12px; }
            .drawer-title-box h3 { font-size: 14px; font-weight: 700; color: #fff; font-family: var(--font-mono); }
            .drawer-time { font-size: 12px; color: var(--text-secondary); font-family: var(--font-mono); }

            .drawer-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 16px; }
            .drawer-card { background: var(--bg-card); border: 1px solid var(--border-color); border-radius: 8px; padding: 16px; box-shadow: 0 2px 8px rgba(0,0,0,0.2); }
            .drawer-card-title { font-size: 12px; font-weight: 700; color: #fff; text-transform: uppercase; letter-spacing: 0.5px; margin-bottom: 12px; display: flex; align-items: center; gap: 6px; border-bottom: 1px solid rgba(255,255,255,0.06); padding-bottom: 6px; }
            
            .prov-grid { display: flex; flex-direction: column; gap: 8px; }
            .prov-item { background: rgba(0,0,0,0.25); border: 1px solid var(--border-color); border-radius: 6px; padding: 8px 12px; font-size: 12px; }
            .prov-label { font-size: 11px; font-weight: 700; color: var(--accent-blue); text-transform: uppercase; margin-bottom: 2px; }
            .prov-val { font-family: var(--font-mono); color: #fff; word-break: break-all; }
            .prov-sub { color: var(--text-muted); font-size: 11px; margin-top: 2px; font-family: var(--font-mono); }

            .min-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; }
            .min-box { background: rgba(0,0,0,0.25); border: 1px solid var(--border-color); border-radius: 6px; padding: 10px; }
            .min-box .lbl { font-size: 10px; font-weight: 700; text-transform: uppercase; color: var(--text-muted); }
            .min-box .val { font-family: var(--font-mono); font-size: 13px; font-weight: 700; color: #fff; margin-top: 2px; word-break: break-all; }

            .optical-inspector { background: #05070a; border: 1px solid var(--border-color); border-radius: 8px; padding: 14px; }
            .optical-viewfinder { position: relative; width: 100%; height: 200px; background: radial-gradient(circle at center, #101520 0%, #05070a 100%); border: 1px solid rgba(88, 166, 255, 0.3); border-radius: 6px; overflow: hidden; display: flex; align-items: center; justify-content: center; }
            .viewfinder-hud { position: absolute; inset: 0; padding: 10px 14px; display: flex; flex-direction: column; justify-content: space-between; pointer-events: none; }
            .hud-top { display: flex; justify-content: space-between; font-size: 11px; font-family: var(--font-mono); color: var(--accent-cyan); text-shadow: 0 0 4px rgba(57,197,187,0.6); }
            .hud-center { display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; }
            .hud-reticle { width: 60px; height: 60px; border: 1px dashed rgba(88, 166, 255, 0.5); border-radius: 50%; display: flex; align-items: center; justify-content: center; position: relative; }
            .hud-reticle::before { content: "+"; color: var(--accent-cyan); font-size: 18px; font-family: var(--font-mono); }
            .hud-banner { background: rgba(248, 81, 73, 0.85); color: #fff; padding: 4px 12px; border-radius: 4px; font-size: 11px; font-weight: 700; font-family: var(--font-mono); margin-top: 8px; letter-spacing: 0.5px; box-shadow: 0 0 10px rgba(248,81,73,0.5); }
            .hud-bottom { display: flex; justify-content: space-between; font-size: 11px; font-family: var(--font-mono); color: var(--text-muted); }

            .burst-reel { display: flex; gap: 8px; margin-top: 10px; overflow-x: auto; padding-bottom: 4px; }
            .burst-thumb { flex: 1; min-width: 90px; background: #12161f; border: 1px solid var(--border-color); border-radius: 4px; padding: 6px; text-align: center; font-size: 10px; font-family: var(--font-mono); color: var(--text-secondary); cursor: pointer; transition: all 0.15s ease; }
            .burst-thumb:hover, .burst-thumb.active { border-color: var(--accent-blue); color: #fff; background: #1b2230; }
            .burst-thumb .frame-seq { font-weight: 700; color: var(--accent-cyan); }
            .burst-thumb .frame-time { font-size: 9px; color: var(--text-muted); margin-top: 2px; }

            .crypto-seal-card { background: rgba(0,0,0,0.3); border: 1px solid var(--border-color); border-radius: 8px; padding: 12px 16px; font-size: 12px; }
            .crypto-line { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; margin-bottom: 6px; }
            .crypto-line:last-child { margin-bottom: 0; }
            .crypto-line strong { color: var(--text-secondary); font-size: 11px; text-transform: uppercase; min-width: 140px; }
            .hash-full { font-family: var(--font-mono); color: var(--accent-blue); background: rgba(88,166,255,0.06); padding: 3px 8px; border-radius: 4px; word-break: break-all; font-size: 11px; border: 1px solid rgba(88,166,255,0.15); }

            .toast { position: fixed; bottom: 24px; right: 24px; background: #1f6feb; color: #fff; padding: 10px 18px; border-radius: 8px; font-size: 13px; font-weight: 600; box-shadow: 0 4px 16px rgba(0,0,0,0.5); opacity: 0; pointer-events: none; transform: translateY(10px); transition: all 0.2s ease; z-index: 9999; }
            .toast.show { opacity: 1; transform: translateY(0); pointer-events: auto; }

            .footer-seal { background: var(--bg-card); border: 1px solid var(--border-color); border-radius: 12px; padding: 20px; text-align: center; font-size: 13px; color: var(--text-secondary); }
"#;

pub const SENTRY_HTML_JS: &str = r#"
            function toggleDrawer(id) {
                var drawer = document.getElementById(id);
                var rowId = id.replace('drawer-', 'tr-');
                var iconId = id.replace('drawer-', 'icon-');
                var row = document.getElementById(rowId);
                var icon = document.getElementById(iconId);
                if (!drawer) return;
                if (drawer.style.display === 'none' || drawer.style.display === '') {
                    drawer.style.display = 'table-row';
                    if (row) row.classList.add('row-expanded');
                    if (icon) icon.textContent = '▼';
                } else {
                    drawer.style.display = 'none';
                    if (row) row.classList.remove('row-expanded');
                    if (icon) icon.textContent = '▶';
                }
            }
            function expandAll() {
                document.querySelectorAll('.drawer-row').forEach(function(d) { d.style.display = 'table-row'; });
                document.querySelectorAll('.toggle-icon').forEach(function(i) { i.textContent = '▼'; });
                document.querySelectorAll('.event-row').forEach(function(r) { r.classList.add('row-expanded'); });
            }
            function collapseAll() {
                document.querySelectorAll('.drawer-row').forEach(function(d) { d.style.display = 'none'; });
                document.querySelectorAll('.toggle-icon').forEach(function(i) { i.textContent = '▶'; });
                document.querySelectorAll('.event-row').forEach(function(r) { r.classList.remove('row-expanded'); });
            }
            function filterTable(sev) {
                var rows = document.querySelectorAll('.event-row');
                document.querySelectorAll('.filter-btn').forEach(function(b) { b.classList.remove('active'); });
                var activeBtn = document.getElementById('btn-filter-' + sev.toLowerCase());
                if (activeBtn) activeBtn.classList.add('active');
                rows.forEach(function(row) {
                    var seq = row.getAttribute('data-seq');
                    var drawer = document.getElementById('drawer-' + seq);
                    var rowSev = (row.getAttribute('data-severity') || '').toUpperCase();
                    var rowSub = (row.getAttribute('data-subsystem') || '').toUpperCase();
                    var match = false;
                    if (sev === 'ALL') match = true;
                    else if (sev === 'ALERT') match = (rowSev === 'ALERT' || rowSev === 'SECURITY');
                    else if (sev === 'CAMERA') match = (rowSub.indexOf('CAMERA') !== -1);
                    else if (sev === 'AUDIO') match = (rowSub.indexOf('AUDIO') !== -1);
                    else if (sev === 'SECURITY') match = (rowSev === 'SECURITY');
                    else match = (rowSev === sev);
                    if (match) {
                        row.style.display = 'table-row';
                    } else {
                        row.style.display = 'none';
                        if (drawer) drawer.style.display = 'none';
                    }
                });
            }
            function searchTable(query) {
                var q = query.toLowerCase().trim();
                document.querySelectorAll('.event-row').forEach(function(row) {
                    var seq = row.getAttribute('data-seq');
                    var drawer = document.getElementById('drawer-' + seq);
                    var text = (row.textContent || '').toLowerCase();
                    if (!q || text.indexOf(q) !== -1) row.style.display = 'table-row';
                    else { row.style.display = 'none'; if (drawer) drawer.style.display = 'none'; }
                });
            }
            function copyText(text) {
                if (navigator.clipboard && navigator.clipboard.writeText) {
                    navigator.clipboard.writeText(text).then(function() { showToast('✔ Copied SHA-256 to clipboard'); }).catch(function() { fallbackCopy(text); });
                } else fallbackCopy(text);
            }
            function fallbackCopy(text) {
                var ta = document.createElement('textarea');
                ta.value = text; ta.style.position = 'fixed'; ta.style.opacity = '0';
                document.body.appendChild(ta); ta.select();
                try { document.execCommand('copy'); showToast('✔ Copied SHA-256 to clipboard'); } catch(e) {}
                document.body.removeChild(ta);
            }
            function showToast(msg) {
                var toast = document.getElementById('sentry-toast');
                if (!toast) return;
                toast.textContent = msg; toast.className = 'toast show';
                setTimeout(function() { toast.className = 'toast'; }, 2500);
            }
"#;
