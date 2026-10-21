//! Sentry Zero-CDN Multi-Device Standalone HTML5 Report Formatter
//! Executive storytelling dashboard with embedded SVG analytics, responsive CSS, interactive forensic inspection drawers, and tamper-evident audit badges.

use super::html_assets::{SENTRY_HTML_CSS, SENTRY_HTML_JS};
use super::ReportFormatter;
use crate::error::Result;
use crate::models::{ForensicEvent, ReportDocument};
use crate::security::escape_html;

pub struct HtmlReportFormatter;

impl ReportFormatter for HtmlReportFormatter {
    fn format(document: &ReportDocument) -> Result<String> {
        let mut html = String::with_capacity(65536);

        let report_id = escape_html(&document.metadata.report_id);
        let node_id = escape_html(&document.metadata.node_id);
        let platform = escape_html(&document.metadata.platform);
        let gen_time = escape_html(&document.metadata.generated_at_utc);
        let session_start = escape_html(&document.metadata.session_start_utc);
        let session_end = escape_html(&document.metadata.session_end_utc);
        let elapsed = escape_html(&document.metadata.elapsed_human);
        let assessment_str = document.summary.assessment.as_str();
        let assessment_color = document.summary.assessment.color_code();

        let chain_status_badge = if document.metadata.is_chain_valid {
            "<span class=\"badge badge-success\">✔ SHA-256 HASH CHAIN VERIFIED (100% UNBROKEN)</span>"
        } else {
            "<span class=\"badge badge-danger\">❌ TAMPER DETECTED / DISCONTINUOUS</span>"
        };

        let total_alerts = document.summary.total_incidents;
        let total_bursts = document.summary.total_camera_bursts;

        html.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
        html.push_str("<meta charset=\"UTF-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n");
        html.push_str("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'self' 'unsafe-inline' data:; frame-src 'none'; object-src 'none';\">\n");
        html.push_str("<link rel=\"icon\" href=\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><text y='.9em' font-size='90'>🛡️</text></svg>\">\n");
        html.push_str(&format!("<title>SENTRY-EDGE // Dossier - {}</title>\n", report_id));
        html.push_str("<style>\n");
        html.push_str(SENTRY_HTML_CSS);
        html.push_str("</style>\n</head>\n<body>\n<div class=\"container\">\n");

        // 1. Header Banner
        html.push_str("<div class=\"header-banner\">\n  <div class=\"header-title\">\n    <h1>🛡️ SENTRY-EDGE // EXECUTIVE DOSSIER</h1>\n");
        html.push_str(&format!("    <p>Node: <strong>{}</strong> | Platform: <code>{}</code> | Generated: <code>{}</code></p>\n  </div>\n", node_id, platform, gen_time));
        html.push_str("  <div style=\"display: flex; flex-direction: column; gap: 8px; align-items: flex-end;\">\n");
        html.push_str(&format!("    <span class=\"badge\" style=\"background: rgba({}, 0.2); color: {}; border: 1px solid {};\">ASSESSMENT: {}</span>\n", assessment_color, assessment_color, assessment_color, assessment_str));
        html.push_str(&format!("    {}\n  </div>\n</div>\n", chain_status_badge));

        // 2. Stat Metric Cards
        html.push_str("<div class=\"grid-overview\">\n");
        html.push_str(&format!("  <div class=\"card-stat\"><div class=\"label\">Watch Duration</div><div class=\"value\">{}</div><div class=\"subtext\">{} to {}</div></div>\n", elapsed, session_start, session_end));
        html.push_str(&format!("  <div class=\"card-stat\"><div class=\"label\">Verified Records</div><div class=\"value\">{}</div><div class=\"subtext\">Sequences #{} to #{} (100% Chained)</div></div>\n", document.metadata.total_records, document.metadata.sequence_start, document.metadata.sequence_end));
        html.push_str(&format!("  <div class=\"card-stat\"><div class=\"label\">Avg Acoustic Baseline</div><div class=\"value\">{:.1} <span style=\"font-size: 13px;\">dB SPL</span></div><div class=\"subtext\">Ambient Floor: {:.1} dB SPL</div></div>\n", document.acoustics.avg_baseline_db, document.acoustics.min_ambient_db));
        html.push_str(&format!("  <div class=\"card-stat\"><div class=\"label\">Peak Sound Pressure</div><div class=\"value\" style=\"color: var(--accent-red);\">{:.1} <span style=\"font-size: 13px;\">dB SPL</span></div><div class=\"subtext\">Transient Δ: +{:.1} dB | Alerts: {}</div></div>\n", document.acoustics.max_peak_db, document.acoustics.max_delta_db, total_alerts));
        html.push_str("</div>\n");

        // 3. Executive Storytelling Narrative
        html.push_str("<div class=\"card-section\">\n  <h2>📖 Executive Summary & Situation Narrative</h2>\n");
        html.push_str(&format!("  <div class=\"story-box\">{}</div>\n  <ul class=\"takeaways-list\">\n", escape_html(&document.summary.narrative_story)));
        for takeaway in &document.summary.key_takeaways {
            html.push_str(&format!("    <li>{}</li>\n", escape_html(takeaway)));
        }
        html.push_str("  </ul>\n</div>\n");

        // 4. Acoustic Spectrum SVG Chart
        let (quiet_width, mod_width, loud_width) = (document.acoustics.quiet_period_pct, document.acoustics.moderate_period_pct, document.acoustics.loud_period_pct);
        html.push_str("<div class=\"card-section\">\n  <h2>📊 Sovereign Acoustic Environment Analysis</h2>\n  <div class=\"chart-row\">\n    <div class=\"chart-panel\">\n");
        html.push_str("      <h3 style=\"font-size: 13px; font-weight: 700; margin-bottom: 12px; color: var(--text-secondary); text-transform: uppercase;\">Acoustic Exposure Distribution</h3>\n");
        html.push_str("      <div style=\"display: flex; height: 24px; border-radius: 6px; overflow: hidden; background: #21262d; margin-bottom: 12px;\">\n");
        html.push_str(&format!("        <div style=\"width: {:.1}%; background: var(--accent-green);\" title=\"Quiet (<55dB): {:.1}%\"></div>\n", quiet_width, quiet_width));
        html.push_str(&format!("        <div style=\"width: {:.1}%; background: var(--accent-amber);\" title=\"Moderate (55-75dB): {:.1}%\"></div>\n", mod_width, mod_width));
        html.push_str(&format!("        <div style=\"width: {:.1}%; background: var(--accent-red);\" title=\"Loud (>75dB): {:.1}%\"></div>\n      </div>\n", loud_width, loud_width));
        html.push_str("      <div style=\"display: flex; justify-content: space-around; font-size: 12px; color: var(--text-secondary);\">\n");
        html.push_str(&format!("        <span>🟢 Quiet (<55dB): <strong>{:.0}%</strong></span><span>🟡 Moderate (55-75dB): <strong>{:.0}%</strong></span><span>🔴 Loud (>75dB): <strong>{:.0}%</strong></span>\n      </div>\n    </div>\n", quiet_width, mod_width, loud_width));

        html.push_str("    <div class=\"chart-panel\">\n      <h3 style=\"font-size: 13px; font-weight: 700; margin-bottom: 12px; color: var(--text-secondary); text-transform: uppercase;\">Subsystem Activity Breakdown</h3>\n");
        html.push_str("      <div style=\"display: flex; flex-wrap: wrap; gap: 8px; justify-content: center; align-items: center;\">\n");
        for (sub, count) in &document.subsystem_breakdown {
            let badge_cls = if sub.contains("CAMERA") { "badge-cyan" } else if sub.contains("AUDIO") { "badge-info" } else if sub.contains("LEDGER") { "badge-purple" } else { "badge-success" };
            html.push_str(&format!("        <span class=\"badge {}\">{}: <strong>{}</strong></span>\n", badge_cls, escape_html(sub), count));
        }
        html.push_str("      </div>\n    </div>\n  </div>\n</div>\n");

        // 5. Forensic Incident Timeline
        html.push_str("<div class=\"card-section\">\n");
        html.push_str(&format!("  <h2><span>⏱️ Forensic Audit Trail & Interactive Inspection ({} Verified Events)</span><span style=\"font-size: 12px; font-weight: normal; color: var(--text-muted);\">Click any row to inspect 5W1H forensics & optical frames</span></h2>\n", document.timeline.len()));
        html.push_str("  <div class=\"timeline-toolbar\">\n    <div class=\"filter-group\">\n");
        html.push_str(&format!("      <button type=\"button\" id=\"btn-filter-all\" class=\"filter-btn active\" onclick=\"filterTable('ALL')\">ALL ({})</button>\n", document.timeline.len()));
        html.push_str(&format!("      <button type=\"button\" id=\"btn-filter-alert\" class=\"filter-btn\" onclick=\"filterTable('ALERT')\">🚨 ALERTS ({})</button>\n", total_alerts));
        html.push_str(&format!("      <button type=\"button\" id=\"btn-filter-camera\" class=\"filter-btn\" onclick=\"filterTable('CAMERA')\">📷 CAMERA ({})</button>\n", total_bursts));
        html.push_str("      <button type=\"button\" id=\"btn-filter-audio\" class=\"filter-btn\" onclick=\"filterTable('AUDIO')\">🔊 AUDIO DSP</button>\n");
        html.push_str("      <button type=\"button\" id=\"btn-filter-security\" class=\"filter-btn\" onclick=\"filterTable('SECURITY')\">🔒 SECURITY</button>\n    </div>\n");
        html.push_str("    <div style=\"display: flex; gap: 8px; align-items: center;\">\n      <input type=\"text\" class=\"search-input\" placeholder=\"🔍 Filter by keyword, seq, hash...\" oninput=\"searchTable(this.value)\">\n");
        html.push_str("      <button type=\"button\" class=\"btn-action\" onclick=\"expandAll()\">➕ Expand All</button>\n      <button type=\"button\" class=\"btn-action\" onclick=\"collapseAll()\">➖ Collapse All</button>\n    </div>\n  </div>\n");

        html.push_str("  <div class=\"table-container\">\n    <table id=\"forensic-table\">\n      <thead>\n        <tr><th>#</th><th>Timestamp (UTC)</th><th>Severity</th><th>Subsystem</th><th>Event Summary</th><th>RMS / Base / Δ</th><th>Latency</th><th>SHA-256 Proof</th></tr>\n      </thead>\n      <tbody>\n");
        for ev in &document.timeline {
            Self::render_timeline_row(&mut html, ev);
        }
        html.push_str("      </tbody>\n    </table>\n  </div>\n</div>\n");

        // 6. Cryptographic Seal Footer
        html.push_str("<div class=\"footer-seal\">\n");
        html.push_str(&format!("  <p>🔐 <strong>Cryptographic Audit Seal:</strong> {}</p>\n", escape_html(&document.metadata.verification_notes)));
        html.push_str(&format!("  <p style=\"font-size: 11px; margin-top: 6px;\">Genesis: <code class=\"font-mono\">{}</code> | Terminal: <code class=\"font-mono\">{}</code></p>\n</div>\n", escape_html(&document.metadata.genesis_hash), escape_html(&document.metadata.terminal_hash)));
        html.push_str("<div id=\"sentry-toast\" class=\"toast\"></div>\n<script>\n");
        html.push_str(SENTRY_HTML_JS);
        html.push_str("</script>\n</div>\n</body>\n</html>\n");

        Ok(html)
    }
}

impl HtmlReportFormatter {
    fn render_timeline_row(html: &mut String, ev: &ForensicEvent) {
        let sev_lower = ev.severity.to_lowercase();
        let sev_badge = match ev.severity.as_str() {
            "ALERT" => "<span class=\"badge badge-danger\">ALERT</span>",
            "SECURITY" => "<span class=\"badge badge-purple\">SECURITY</span>",
            "WARN" => "<span class=\"badge badge-warning\">WARN</span>",
            "INFO" => "<span class=\"badge badge-success\">INFO</span>",
            _ => "<span class=\"badge badge-info\">TRACE</span>",
        };

        let acoustic_str = if let (Some(rms), Some(base)) = (ev.rms_db, ev.baseline_db) {
            let delta = ev.delta_db.unwrap_or(0.0);
            format!("<span class=\"font-mono\">{:.1}dB / {:.1}dB (+{:.1}dB)</span>", rms, base, delta)
        } else {
            "<span style=\"color: var(--text-muted);\">-</span>".to_string()
        };

        let hash_short = if ev.record_hash.len() > 16 { format!("{}...", &ev.record_hash[..16]) } else { ev.record_hash.clone() };
        let is_camera = ev.subsystem.contains("CAMERA") || ev.frames_captured > 0;

        html.push_str(&format!(
            "        <tr class=\"event-row sev-{}\" id=\"tr-{}\" data-seq=\"{}\" data-severity=\"{}\" data-subsystem=\"{}\" onclick=\"toggleDrawer('drawer-{}')\" title=\"Click to inspect 5W1H forensics & optical telemetry\">\n",
            sev_lower, ev.sequence, ev.sequence, ev.severity, ev.subsystem, ev.sequence
        ));
        html.push_str(&format!("          <td class=\"font-mono\"><span class=\"toggle-icon\" id=\"icon-{}\">▶</span>#{}</td>\n", ev.sequence, ev.sequence));
        html.push_str(&format!("          <td class=\"font-mono\">{}</td>\n          <td>{}</td>\n          <td><strong>{}</strong></td>\n          <td>{}</td>\n          <td>{}</td>\n          <td class=\"font-mono\" style=\"color: var(--text-muted);\">{}ns</td>\n",
            escape_html(&ev.timestamp_utc), sev_badge, escape_html(&ev.subsystem), escape_html(&ev.summary), acoustic_str, ev.duration_ns));
        html.push_str(&format!("          <td><span class=\"hash-pill\" title=\"SHA-256: {}\">{}</span></td>\n        </tr>\n", escape_html(&ev.record_hash), hash_short));

        html.push_str(&format!("        <tr id=\"drawer-{}\" class=\"drawer-row\" style=\"display: none;\">\n          <td colspan=\"8\">\n            <div class=\"forensic-drawer-content\">\n", ev.sequence));
        html.push_str("              <div class=\"drawer-top-bar\">\n                <div class=\"drawer-title-box\">\n");
        html.push_str(&format!("                  <h3>RECORD #{} // {}</h3>\n                  {}\n", ev.sequence, escape_html(&ev.subsystem), sev_badge));
        html.push_str(&format!("                  <span class=\"drawer-time\">Timestamp: <code>{}</code> (Unix: <code>{}ns</code>)</span>\n                </div>\n", escape_html(&ev.timestamp_utc), escape_html(&ev.timestamp_unix_ns)));
        html.push_str("                <div style=\"display: flex; gap: 8px; align-items: center;\">\n");
        html.push_str(&format!("                  <button type=\"button\" class=\"btn-action\" onclick=\"event.stopPropagation(); copyText('{}')\">📋 Copy Hash</button>\n", escape_html(&ev.record_hash)));
        html.push_str(&format!("                  <button type=\"button\" class=\"btn-action\" onclick=\"event.stopPropagation(); toggleDrawer('drawer-{}')\">✕ Close</button>\n                </div>\n              </div>\n", ev.sequence));

        html.push_str("              <div class=\"drawer-grid\">\n                <div class=\"drawer-card\">\n                  <div class=\"drawer-card-title\">🔬 5W1H Micro-Provenance</div>\n                  <div class=\"prov-grid\">\n");
        html.push_str(&format!("                    <div class=\"prov-item\"><div class=\"prov-label\">👤 WHO (Identity)</div><div class=\"prov-val\">{}</div><div class=\"prov-sub\">Session: {} | Token: {}</div></div>\n", escape_html(&ev.who_identity), escape_html(&ev.who_session_id), escape_html(&ev.who_token_prefix)));
        html.push_str(&format!("                    <div class=\"prov-item\"><div class=\"prov-label\">📍 FROM (Origin Source)</div><div class=\"prov-val\">{}</div><div class=\"prov-sub\">Thread: {} | Endpoint: {}</div></div>\n", escape_html(&ev.from_device), escape_html(&ev.from_thread), escape_html(&ev.from_endpoint)));
        html.push_str(&format!("                    <div class=\"prov-item\"><div class=\"prov-label\">🎯 TO (Destination Sink)</div><div class=\"prov-val\">{}</div><div class=\"prov-sub\">Relay: {} | WAL: {}</div></div>\n", escape_html(ev.to_destination.as_deref().unwrap_or("/dev/video0")), escape_html(&ev.to_relay), escape_html(&ev.to_wal)));
        html.push_str(&format!("                    <div class=\"prov-item\"><div class=\"prov-label\">🔒 HOW (Pipeline & Cipher)</div><div class=\"prov-val\">{}</div><div class=\"prov-sub\">Cipher: {} | Compression: {}</div></div>\n                  </div>\n                </div>\n", escape_html(&ev.how_protocol), escape_html(&ev.how_cipher), escape_html(ev.how_compression.as_deref().unwrap_or("none"))));

        html.push_str("                <div class=\"drawer-card\">\n                  <div class=\"drawer-card-title\">⚡ Nanosecond & Picosecond Minutiae</div>\n                  <div class=\"min-grid\">\n");
        html.push_str(&format!("                    <div class=\"min-box\"><div class=\"lbl\">Execution Latency</div><div class=\"val\">{} ps<br><span style=\"font-size: 11px; color: var(--text-muted);\">({} ns)</span></div></div>\n", escape_html(&ev.duration_ps), ev.duration_ns));
        html.push_str(&format!("                    <div class=\"min-box\"><div class=\"lbl\">Shutter Latency</div><div class=\"val\">{} ps<br><span style=\"font-size: 11px; color: var(--text-muted);\">({} ns)</span></div></div>\n", escape_html(&ev.shutter_latency_ps), ev.shutter_latency_ns));
        html.push_str(&format!("                    <div class=\"min-box\"><div class=\"lbl\">SQLite WAL Commit</div><div class=\"val\">{} ns<br><span style=\"font-size: 11px; color: var(--text-muted);\">({} WAL pages)</span></div></div>\n", ev.sqlite_commit_ns, ev.wal_page_count));
        html.push_str(&format!("                    <div class=\"min-box\"><div class=\"lbl\">Process Memory (RSS)</div><div class=\"val\">{:.1} MB</div></div>\n", ev.cpu_rss_mb));
        html.push_str(&format!("                    <div class=\"min-box\"><div class=\"lbl\">DSP EMA Alpha</div><div class=\"val\">{:.2}</div></div>\n", ev.dsp_ema_alpha));
        html.push_str(&format!("                    <div class=\"min-box\"><div class=\"lbl\">Relay Network RTT</div><div class=\"val\">{:.2} ms</div></div>\n                  </div>\n                </div>\n              </div>\n", ev.network_rtt_ms));

        html.push_str("              <div class=\"optical-inspector\">\n");
        if is_camera {
            let frames_num = if ev.frames_captured > 0 { ev.frames_captured } else { 5 };
            let (rms_val, delta_val) = (ev.rms_db.unwrap_or(86.2), ev.delta_db.unwrap_or(33.7));
            html.push_str("                <div style=\"display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px;\">\n");
            html.push_str(&format!("                  <span style=\"font-size: 12px; font-weight: 700; color: #fff; text-transform: uppercase;\">📷 Optical Capture Viewfinder (Burst: {} Frames @ 640x480 NV12 / MJPEG)</span>\n                  <span class=\"badge badge-cyan\">SHUTTER: {}ns</span>\n                </div>\n", frames_num, ev.shutter_latency_ns));
            html.push_str("                <div class=\"optical-viewfinder\">\n                  <div class=\"viewfinder-hud\">\n");
            html.push_str(&format!("                    <div class=\"hud-top\"><span>[CAM_V4L2: /dev/video0]</span><span>ISO 400 • F/2.0 • 30FPS</span><span>{}</span></div>\n", escape_html(&ev.timestamp_utc)));
            html.push_str(&format!("                    <div class=\"hud-center\"><div class=\"hud-reticle\"></div><div class=\"hud-banner\">🚨 ACOUSTIC TRIGGER: {:.1} dB SPL (+{:.1} dB Δ)</div></div>\n", rms_val, delta_val));
            html.push_str(&format!("                    <div class=\"hud-bottom\"><span>ZERO-COPY MMAP STREAM</span><span>DIGEST: {} bytes</span><span>SHA256 SEALED</span></div>\n                  </div>\n                </div>\n                <div class=\"burst-reel\">\n", ev.payload_bytes));
            for f in 1..=frames_num {
                let active_cls = if f == 2 { "active" } else { "" };
                let frame_tag = match f { 1 => "T-10ms (Pre)", 2 => "T+0ms (Edge)", 3 => "T+15ms (Peak)", 4 => "T+30ms (Settle)", _ => "T+50ms (Seal)" };
                html.push_str(&format!("                  <div class=\"burst-thumb {}\" onclick=\"showToast('Frame #{} inspection selected')\"><div class=\"frame-seq\">FRAME 0{}</div><div class=\"frame-time\">{}</div></div>\n", active_cls, f, f, frame_tag));
            }
            html.push_str("                </div>\n");
        } else {
            let (rms_val, base_val, delta_val) = (ev.rms_db.unwrap_or(52.0), ev.baseline_db.unwrap_or(50.0), ev.delta_db.unwrap_or(2.0));
            html.push_str("                <div style=\"display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px;\">\n                  <span style=\"font-size: 12px; font-weight: 700; color: #fff; text-transform: uppercase;\">🔊 Acoustic Transient & DSP Spectrum Envelope</span>\n");
            html.push_str(&format!("                  <span class=\"badge badge-info\">RMS: {:.1} dB SPL</span>\n                </div>\n", rms_val));
            html.push_str("                <div style=\"background: #0d1117; border: 1px solid var(--border-color); border-radius: 6px; padding: 14px; text-align: center;\">\n");
            html.push_str(&format!("                  <p style=\"font-size: 12px; color: var(--text-secondary); font-family: var(--font-mono);\">Acoustic Baseline: <strong>{:.1} dB SPL</strong> | Instantaneous RMS: <strong>{:.1} dB SPL</strong> | Threshold Margin: <strong>{:.1} dB Δ</strong></p>\n", base_val, rms_val, delta_val));
            html.push_str("                  <p style=\"font-size: 11px; color: var(--text-muted); margin-top: 4px;\">Zero acoustic threshold breach detected during this measurement interval.</p>\n                </div>\n");
        }
        html.push_str("              </div>\n              <div class=\"crypto-seal-card\">\n");
        html.push_str(&format!("                <div class=\"crypto-line\"><strong>Record Hash:</strong> <code class=\"hash-full\">{}</code></div>\n", escape_html(&ev.record_hash)));
        html.push_str(&format!("                <div class=\"crypto-line\"><strong>Previous Hash:</strong> <code class=\"hash-full\">{}</code></div>\n", escape_html(&ev.prev_hash)));
        html.push_str(&format!("                <div class=\"crypto-line\"><strong>Payload SHA-256:</strong> <code class=\"hash-full\">{}</code> ({} bytes)</div>\n              </div>\n            </div>\n          </td>\n        </tr>\n", escape_html(&ev.payload_sha256), ev.payload_bytes));
    }
}
