use crate::types::*;

/// How far below the delivery target, in LU, an export's delivered loudness
/// must fall before the export says the target was not reached
/// (`target_not_reached`). Auto gain staging's receipt carries its target
/// past the same shortfall (`gain_staging::receipt_target_lufs`).
pub const TARGET_NOT_REACHED_LU: f32 = 0.25;

#[tauri::command]
pub async fn run_export_checks(
    report: ExportReport,
    source_analysis: Option<AnalysisResult>,
    settings: Option<MasteringSettings>,
) -> CommandResult<Vec<QualityCheck>> {
    Ok(export_checks_for_report(
        &report,
        source_analysis.as_ref(),
        settings.as_ref(),
    ))
}

pub fn export_checks_for_report(
    report: &ExportReport,
    source_analysis: Option<&AnalysisResult>,
    settings: Option<&MasteringSettings>,
) -> Vec<QualityCheck> {
    let mut checks = Vec::new();

    if report.measurements_are_rendered && report.measured_true_peak_dbtp.is_finite() {
        if let Some(settings) = settings {
            let ceiling = settings.effective_ceiling_dbtp();
            if report.measured_true_peak_dbtp > ceiling + 1e-5 {
                checks.push(QualityCheck {
                    level: QualityLevel::Warning,
                    code: "delivery_ceiling_exceeded".into(),
                    message: format!("Delivered true peak is {:.2} dBTP, above the requested {ceiling:.2} dBTP ceiling by {:.2} dB. Review this export before delivery.", report.measured_true_peak_dbtp, report.measured_true_peak_dbtp - ceiling),
                });
            }
        }
    }

    if report.measured_true_peak_dbtp > -0.1 {
        checks.push(QualityCheck {
            level: QualityLevel::Warning,
            code: "true_peak_high".to_string(),
            message: format!(
                "True peak is {:.2} dBTP — near or above full scale, which risks inter-sample clipping. Most delivery platforms want -1.0 dBTP or lower.",
                report.measured_true_peak_dbtp
            ),
        });
    } else if report.measured_true_peak_dbtp > -1.0 {
        // Streaming-headroom advisory for the narrow gray zone between the
        // high-true-peak -0.1 dBTP threshold above (also advisory) and the
        // typical -1.0 dBTP streaming ceiling below. This is a general
        // subsequent-encoding advisory, distinct from the actual decoded
        // delivery's requested-ceiling check above. There is no universal
        // one-dB bound on lossy peak growth.
        checks.push(QualityCheck {
            level: QualityLevel::Warning,
            code: "streaming_headroom_low".to_string(),
            message: format!(
                "True peak is {:.2} dBTP, leaving limited headroom for later lossy encoding. Peak growth depends on the audio and codec; consider a lower ceiling when further encoding is expected.",
                report.measured_true_peak_dbtp
            ),
        });
    }

    if report.measured_lufs > -8.0 {
        checks.push(QualityCheck {
            level: QualityLevel::Warning,
            code: "lufs_very_loud".to_string(),
            message: format!(
                "Integrated loudness is {:.1} LUFS. This is louder than typical streaming targets and may sound flat.",
                report.measured_lufs
            ),
        });
    }

    // 2026-06-09 export-metrics inquiry — landed-short-of-target advisory.
    // The LUFS landing is ceiling-bounded (engine.rs::ceiling_bounded_landing_delta_db):
    // upward gain stops when true peak reaches the delivery ceiling, so
    // high-crest material can deliver below the requested target. Surface the
    // shortfall at export time instead of leaving it discoverable only by
    // external measurement. Info-level: the ceiling protecting the master is
    // the design, not a defect. Gated on measurements_are_rendered so the
    // legacy source-analysis fallback (album path) can never compare a SOURCE
    // loudness against the delivery target.
    if report.measurements_are_rendered && report.measured_lufs.is_finite() {
        if let Some(s) = settings {
            if let Some(target) = s.effective_target_lufs() {
                let shortfall = target - report.measured_lufs;
                if shortfall > TARGET_NOT_REACHED_LU {
                    let ceiling = s.effective_ceiling_dbtp();
                    let exceeded = report.measured_true_peak_dbtp > ceiling + 1e-5;
                    let reason = if exceeded {
                        "the delivered peak also exceeds the requested ceiling and needs review"
                            .to_string()
                    } else if report.measured_true_peak_dbtp >= ceiling - 0.1 {
                        format!(
                            "the {ceiling:.1} dBTP ceiling capped the loudness push (true peak is at the ceiling)"
                        )
                    } else {
                        "the loudness landing could not push further".to_string()
                    };
                    let action = if exceeded {
                        "Review the decoded export and consider lowering the ceiling before exporting again."
                    } else {
                        "Use a lower target or a higher ceiling if this master should be louder."
                    };
                    checks.push(QualityCheck {
                        level: QualityLevel::Info,
                        code: "target_not_reached".to_string(),
                        message: format!(
                            "Delivered {:.1} LUFS — {shortfall:.1} LU below the {target:.1} LUFS target; {reason}. {action}",
                            report.measured_lufs
                        ),
                    });
                }
            }
        }
    }

    // Auto gain staging on Reach target may limit far past the 6 dB where
    // Clean stops, to get to the target (verification item V13). The line
    // shows the figure while auditioning; the export says so too. Advice,
    // never a block: Reach target is the mode the user chose. The load is
    // the receipt line's own figure. The note names the two modes as the
    // tabs do, `Push to target` and `Stay clean` (owner, 2026-12-14; keep in
    // sync with `AUTO_GAIN_STAGING_COPY`, checked by
    // `smart-feature-parity.test.ts`).
    if report.measurements_are_rendered {
        let reach_target = settings.is_some_and(|s| {
            s.advanced
                .auto_gain_staging
                .is_some_and(|a| a.enabled && a.priority == LoudnessPriority::ReachTarget)
        });
        let load = report
            .auto_gain_staging_digest
            .as_deref()
            .and_then(crate::gain_staging::receipt_limiting_db);
        let target = settings.and_then(MasteringSettings::effective_target_lufs);
        if let (true, Some(load), Some(target)) = (reach_target, load, target) {
            if load > crate::gain_staging::CLEAN_LIMIT_DB {
                checks.push(QualityCheck {
                    level: QualityLevel::Info,
                    code: "reach_target_heavy_limiting".to_string(),
                    message: format!(
                        "Push to target limited this song by up to {load:.1} dB to get to {target:.1} LUFS. Check it by ear. Stay clean stops at {:.0} dB.",
                        crate::gain_staging::CLEAN_LIMIT_DB
                    ),
                });
            }
        }
    }

    if report.measured_dynamic_range_lu < 5.0 {
        // LRA describes longer-term loudness variation, not transient dynamics
        // or proof of compression. Identify delivered versus fallback values.
        let subject = if report.measurements_are_rendered {
            "Delivered loudness range (LRA)"
        } else {
            "Loudness range (LRA)"
        };
        let dr = report.measured_dynamic_range_lu;
        checks.push(QualityCheck {
            level: QualityLevel::Info,
            code: "dynamic_range_low".to_string(),
            message: format!(
                "{subject} is {dr:.1} LU: little longer-term loudness variation. This does not measure transient dynamics."
            ),
        });
    }

    if !matches!(
        report.destination_format.as_str(),
        "mp3" | "m4a" | "aac" | "ogg"
    ) && report.bit_depth < 16
    {
        checks.push(QualityCheck {
            level: QualityLevel::Critical,
            code: "bit_depth_low".to_string(),
            message: format!(
                "Bit depth {} is below 16. Not suitable for delivery.",
                report.bit_depth
            ),
        });
    }

    if let Some(expected_sample_rate) =
        settings.and_then(MasteringSettings::requested_delivery_sample_rate)
    {
        let expected_sample_rate = if let Some(delivered) = &report.delivered_format {
            delivered.encoding.delivery_rate(expected_sample_rate)
        } else if report.destination_format == "mp3" {
            crate::mp3::delivery_rate(expected_sample_rate)
        } else {
            expected_sample_rate
        };
        if report.sample_rate != expected_sample_rate {
            checks.push(QualityCheck {
                level: QualityLevel::Critical,
                code: "sample_rate_mismatch".to_string(),
                message: format!(
                    "Rendered sample rate {} Hz does not match the requested delivery rate {} Hz.",
                    report.sample_rate, expected_sample_rate
                ),
            });
        }
    }

    if !report.measured_lufs.is_finite() {
        checks.push(QualityCheck {
            level: QualityLevel::Critical,
            code: "non_finite_metering".to_string(),
            message: "LUFS measurement is not finite. Re-analyze and export again.".to_string(),
        });
    }

    // Listening suggestion when the source has low LRA and Preset mode asks
    // for moderate-to-heavy compression density (> 0.3). Manual mode is an
    // explicit user decision; Off mode bypasses the creative compressor.
    // Advisory only — does not block export.
    if let (Some(analysis), Some(s)) = (source_analysis, settings) {
        let default_density = if matches!(s.preset, Preset::Custom { .. }) {
            0.0
        } else {
            0.5
        };
        let density = s.advanced.compression_density.unwrap_or(default_density);
        if analysis.dynamic_range_lu < 6.0
            && density > 0.3
            && matches!(s.advanced.compression_mode, CompressionMode::Preset)
        {
            checks.push(QualityCheck {
                level: QualityLevel::Info,
                code: "comp_density_on_compressed_source".to_string(),
                message:
                    "Source loudness range (LRA) is low. Compare with compression Off to judge transient movement by ear."
                        .to_string(),
            });
        }
    }

    if checks.is_empty() {
        checks.push(QualityCheck {
            level: QualityLevel::Info,
            code: "export_ok".to_string(),
            message: "No issues detected in measured values.".to_string(),
        });
    }

    checks
}

#[tauri::command]
pub async fn open_output(output_path: String) -> CommandResult<()> {
    if output_path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let path = std::path::Path::new(&output_path);
    if crate::files::has_parent_dir_component(path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {output_path}"
        )));
    }
    if !path.exists() {
        return Err(CommandError::Io(format!(
            "path does not exist: {output_path}"
        )));
    }

    #[cfg(target_os = "windows")]
    {
        // /select, opens Explorer at the parent folder with the file highlighted.
        std::process::Command::new("explorer")
            .arg("/select,")
            .arg(&output_path)
            .spawn()
            .map_err(|e| CommandError::Io(format!("failed to open Explorer: {e}")))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(&output_path)
            .spawn()
            .map_err(|e| CommandError::Io(format!("failed to open Finder: {e}")))?;
        Ok(())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let parent = path.parent().unwrap_or(path);
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map_err(|e| CommandError::Io(format!("failed to open file manager: {e}")))?;
        Ok(())
    }
}

/// Owner finding 2026-07-08: Track Master pre-filled the SAME
/// `<stem>_mastered.wav` suggestion on every export, so a second export of the
/// same track offered an overwrite and the only guard was the OS replace
/// prompt. "Exports never overwrite prior renders by default" is the app's
/// promise, not the OS's — so the suggestion itself must dodge collisions:
/// first free of `<name>.wav`, `<name>-2.wav`, `<name>-3.wav`, …. The
/// directory not existing (first-ever export, or a stale remembered dir)
/// means the base name is trivially free. The user can still type any name
/// they want in the dialog — this only changes the default.
#[tauri::command]
pub fn suggest_export_filename(directory: String, file_name: String) -> String {
    let dir = std::path::Path::new(&directory);
    if !dir.is_dir() || !dir.join(&file_name).exists() {
        return file_name;
    }
    let (stem, ext) = match file_name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (file_name.clone(), String::new()),
    };
    for n in 2..10_000u32 {
        let candidate = format!("{stem}-{n}{ext}");
        if !dir.join(&candidate).exists() {
            return candidate;
        }
    }
    file_name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_name_suggestion_never_offers_an_existing_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let d = dir.path().to_string_lossy().to_string();
        let name = "song_mastered.wav".to_string();

        // Empty dir (and a nonexistent dir): base name is free.
        assert_eq!(
            suggest_export_filename(d.clone(), name.clone()),
            "song_mastered.wav"
        );
        assert_eq!(
            suggest_export_filename(format!("{d}/nope"), name.clone()),
            "song_mastered.wav"
        );

        // First render exists -> suggest -2; then -3; extension preserved.
        std::fs::write(dir.path().join("song_mastered.wav"), b"x").unwrap();
        assert_eq!(
            suggest_export_filename(d.clone(), name.clone()),
            "song_mastered-2.wav"
        );
        std::fs::write(dir.path().join("song_mastered-2.wav"), b"x").unwrap();
        assert_eq!(
            suggest_export_filename(d.clone(), name),
            "song_mastered-3.wav"
        );

        // Extensionless names still get suffixed rather than clobbered.
        std::fs::write(dir.path().join("raw"), b"x").unwrap();
        assert_eq!(suggest_export_filename(d, "raw".to_string()), "raw-2");
    }

    fn settings(target_lufs: Option<f32>, ceiling_dbtp: Option<f32>) -> MasteringSettings {
        MasteringSettings {
            preset: Preset::Universal,
            intensity: 0.5,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                lufs_offset_db: target_lufs,
                ceiling_dbtp,
                ..Default::default()
            },
        }
    }

    fn report(measured_lufs: f32, measured_tp: f32, rendered: bool) -> ExportReport {
        ExportReport {
            delivered_format: None,
            track_id: TrackId("t1".to_string()),
            output_path: "C:/out/master.wav".to_string(),
            measured_lufs,
            measured_true_peak_dbtp: measured_tp,
            measured_dynamic_range_lu: 10.9,
            source_format: "wav".to_string(),
            destination_format: "wav".to_string(),
            sample_rate: 96_000,
            bit_depth: 32,
            effective_adaptive_strength: 0.5,
            source_profile_digest: None,
            smart_match_digest: None,
            auto_gain_staging_digest: None,
            auto_gain_staging_target_lufs: None,
            confidence_digest: None,
            compression_digest: None,
            measurements_are_rendered: rendered,
            checks: Vec::new(),
        }
    }

    fn codes(checks: &[QualityCheck]) -> Vec<&str> {
        checks.iter().map(|c| c.code.as_str()).collect()
    }

    #[test]
    fn requested_ceiling_misses_are_reported_below_the_generic_streaming_threshold() {
        let delivered = report(-15., -1.8, true);
        let settings = settings(Some(-14.), Some(-2.));
        let checks = export_checks_for_report(&delivered, None, Some(&settings));
        let peak = checks
            .iter()
            .find(|c| c.code == "delivery_ceiling_exceeded")
            .unwrap();
        assert!(matches!(peak.level, QualityLevel::Warning));
        assert!(peak.message.contains("-2.00") && peak.message.contains("0.20"));
        let target = checks
            .iter()
            .find(|c| c.code == "target_not_reached")
            .unwrap();
        assert!(!target.message.contains("at the ceiling"));
        assert!(!target.message.contains("higher ceiling"));
        let estimate = report(-15., -1.8, false);
        assert!(
            !codes(&export_checks_for_report(&estimate, None, Some(&settings)))
                .contains(&"delivery_ceiling_exceeded")
        );
    }

    #[test]
    fn low_lra_is_an_observation_not_a_compression_warning() {
        let mut measured = report(-14.0, -1.1, true);
        measured.measured_dynamic_range_lu = 0.0;
        let checks = export_checks_for_report(&measured, None, None);
        let lra = checks
            .iter()
            .find(|check| check.code == "dynamic_range_low")
            .unwrap();
        assert!(matches!(lra.level, QualityLevel::Info));
        assert!(lra.message.contains("LRA"));
        assert!(!lra.message.contains("compressed"));
    }

    /// V13 (2026-12-11): a Reach target export that limited past the 6 dB
    /// where Clean stops says so, as advice. The figure is the receipt
    /// line's own.
    #[test]
    fn reach_target_heavy_limiting_is_noted_on_the_export() {
        let line = |limiting: &str, stop: &str| {
            Some(format!(
                "Auto gain staging: level in +1.2 dB \u{b7} limiter drive +9.0 dB \u{b7} limiting {limiting} dB{stop}"
            ))
        };
        let with_priority = |priority: LoudnessPriority| {
            let mut s = settings(Some(-9.0), Some(-1.0));
            s.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
                enabled: true,
                priority,
            });
            s
        };
        let reach = with_priority(LoudnessPriority::ReachTarget);
        let note = |digest: Option<String>, s: &MasteringSettings| {
            let mut exported = report(-9.0, -1.2, true);
            exported.auto_gain_staging_digest = digest;
            export_checks_for_report(&exported, None, Some(s))
                .into_iter()
                .find(|c| c.code == "reach_target_heavy_limiting")
        };

        let found = note(line("9.4", ""), &reach).expect("the note");
        assert!(matches!(found.level, QualityLevel::Info));
        assert_eq!(
            found.message,
            "Push to target limited this song by up to 9.4 dB to get to -9.0 LUFS. Check it by ear. Stay clean stops at 6 dB."
        );
        // Also when the search stopped by the peak check.
        assert!(note(line("11.0", " \u{b7} stopped by the peak check"), &reach).is_some());
        // At or under Clean's limit: nothing to say.
        assert!(note(line("6.0", ""), &reach).is_none());
        assert!(note(line("2.3", ""), &reach).is_none());
        // Clean never limits past it, and says so itself when it stops there.
        let clean = with_priority(LoudnessPriority::Clean);
        assert!(note(line("9.4", ""), &clean).is_none());
        // The switch off, no line, or a song that never used the feature.
        assert!(note(Some("Auto gain staging: off".into()), &reach).is_none());
        assert!(note(None, &reach).is_none());
        assert!(note(line("9.4", ""), &settings(Some(-9.0), Some(-1.0))).is_none());
        // A report whose numbers are not the render's own says nothing.
        let mut legacy = report(-9.0, -1.2, false);
        legacy.auto_gain_staging_digest = line("9.4", "");
        assert!(
            !codes(&export_checks_for_report(&legacy, None, Some(&reach)))
                .contains(&"reach_target_heavy_limiting")
        );
    }

    /// The inquiry scenario: -9 target, -1 ceiling, delivered -10.26 LUFS with
    /// TP parked at the ceiling -> Info note naming the shortfall and reason.
    #[test]
    fn landed_short_at_ceiling_fires_info_note() {
        let s = settings(Some(-9.0), Some(-1.0));
        let checks = export_checks_for_report(&report(-10.26, -1.0, true), None, Some(&s));
        let note = checks
            .iter()
            .find(|c| c.code == "target_not_reached")
            .expect("shortfall note must fire");
        assert!(matches!(note.level, QualityLevel::Info), "{:?}", note.level);
        assert!(note.message.contains("-10.3 LUFS"), "{}", note.message);
        assert!(note.message.contains("1.3 LU below"), "{}", note.message);
        assert!(
            note.message.contains("-9.0 LUFS target"),
            "{}",
            note.message
        );
        assert!(note.message.contains("ceiling capped"), "{}", note.message);
        // The historical -0.97 fixture is an actual ceiling miss, even though
        // its old wording called that reading "at" a -1 dBTP ceiling.
        let over = export_checks_for_report(&report(-10.26, -0.97, true), None, Some(&s));
        assert!(codes(&over).contains(&"delivery_ceiling_exceeded"));
        let note = over
            .iter()
            .find(|c| c.code == "target_not_reached")
            .unwrap();
        assert!(note.message.contains("exceeds the requested ceiling"));
        assert!(!note.message.contains("ceiling capped"));
    }

    /// Landing on target (within the 0.25 LU band) stays quiet.
    #[test]
    fn on_target_no_note() {
        let s = settings(Some(-9.0), Some(-1.0));
        let checks = export_checks_for_report(&report(-9.05, -1.2, true), None, Some(&s));
        assert!(
            !codes(&checks).contains(&"target_not_reached"),
            "{checks:?}"
        );
    }

    /// Delivering louder than target (downward landing applied in full) never
    /// reads as a shortfall.
    #[test]
    fn louder_than_target_no_note() {
        let s = settings(Some(-9.0), Some(-1.0));
        let checks = export_checks_for_report(&report(-8.0, -1.4, true), None, Some(&s));
        assert!(
            !codes(&checks).contains(&"target_not_reached"),
            "{checks:?}"
        );
    }

    /// The legacy source-analysis fallback (album path) must never compare a
    /// SOURCE loudness against the delivery target.
    #[test]
    fn source_fallback_never_fires() {
        let s = settings(Some(-9.0), Some(-1.0));
        let checks = export_checks_for_report(&report(-16.3, -3.9, false), None, Some(&s));
        assert!(
            !codes(&checks).contains(&"target_not_reached"),
            "{checks:?}"
        );
    }

    /// No effective target (Custom profile, no advanced offset) -> the landing
    /// never ran, so there is no target to miss.
    #[test]
    fn no_target_no_note() {
        let s = settings(None, Some(-1.0));
        let checks = export_checks_for_report(&report(-16.3, -3.9, true), None, Some(&s));
        assert!(
            !codes(&checks).contains(&"target_not_reached"),
            "{checks:?}"
        );
    }
}
