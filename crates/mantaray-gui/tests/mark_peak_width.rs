//! The region Mark Peak and Peak Info draw about the marker, on the peaks
//! that showed the fault: a pulser line about 1.2 channels FWHM measured a
//! negative net area, because the region was so narrow that the background
//! channels at its ends sat on the peak itself.
//!
//! The counts below are the pulser peak as it was measured (channels 6658,
//! 6659 and 6660), here on zero background so the true answer is exact.

use mantaray_core::{ShapeCalibration, Spectrum};
use mantaray_gui::app::{Action, App};

const PULSER: [(usize, u64); 3] = [(6658, 422), (6659, 1212), (6660, 152)];
const PULSER_AREA: f64 = 1786.0;

/// An application with the pulser peak open in a buffer, its shape
/// calibration saying 1.2 channels FWHM, as the bench spectrum's did.
fn pulser_app() -> App {
    let mut spectrum = Spectrum::new(8192);
    spectrum.live_time = 100.0;
    spectrum.real_time = 100.0;
    for (channel, count) in PULSER {
        spectrum.channels[channel] = count;
    }
    spectrum.shape_calibration = Some(ShapeCalibration::new([1.2, 0.0, 0.0]));
    let mut app = App::headless();
    app.open_buffer("Pulser".into(), spectrum, None);
    app
}

/// A wide line, FWHM 8 channels, on a flat background of 10 a channel, with
/// the true net area of its counts.
fn wide_app() -> (App, f64) {
    gaussian_app(8.0)
}

/// A Gaussian line of the given FWHM centred on channel 500, on a flat
/// background of 10 a channel, its shape calibration saying that FWHM, with
/// the true net area of its counts.
fn gaussian_app(fwhm: f64) -> (App, f64) {
    let mut spectrum = Spectrum::new(1024);
    spectrum.live_time = 100.0;
    spectrum.real_time = 100.0;
    let sigma = fwhm / 2.3548;
    let mut area = 0.0;
    for (channel, count) in spectrum.channels[..1024].iter_mut().enumerate() {
        let offset = channel as f64 - 500.0;
        let peak = (2000.0 * (-0.5 * (offset / sigma).powi(2)).exp()) as u64;
        area += peak as f64;
        *count = 10 + peak;
    }
    spectrum.shape_calibration = Some(ShapeCalibration::new([fwhm, 0.0, 0.0]));
    let mut app = App::headless();
    app.open_buffer("Gaussian".into(), spectrum, None);
    (app, area)
}

fn peak_info(app: &App) -> &mantaray_core::PeakInfo {
    let index = app.active.expect("active");
    app.windows[index]
        .peak_info
        .as_ref()
        .expect("peak information")
}

fn assert_net_area(app: &App, expected: f64, tolerance: f64) {
    let info = peak_info(app);
    assert!(
        info.net_area > 0.0 && (info.net_area - expected).abs() <= tolerance * expected,
        "net area should be within {:.0} % of {expected:.0}, got {:.1} \
         (gross {:.1}, background {:.1}, region {}..{})",
        tolerance * 100.0,
        info.net_area,
        info.gross_area,
        info.background,
        info.roi.start,
        info.roi.end
    );
}

#[test]
fn mark_peak_on_a_narrow_peak_keeps_the_background_channels_off_it() {
    // On the tallest channel, and one channel off it.
    for marker in [6659, 6660] {
        let mut app = pulser_app();
        app.apply_action(Action::Marker(marker));
        app.apply_action(Action::MarkPeak);
        app.apply_action(Action::PeakInfoAtMarker);
        assert_net_area(&app, PULSER_AREA, 0.01);
        assert_eq!(peak_info(&app).background, 0.0, "the background is zero");

        let region = peak_info(&app).roi;
        for (channel, _) in PULSER {
            assert!(
                channel >= region.start + 3 && channel + 3 <= region.end,
                "channel {channel} of the peak lies in the background channels of {}..{}",
                region.start,
                region.end
            );
        }
    }
}

#[test]
fn peak_info_without_a_region_on_a_narrow_peak_measures_all_of_it() {
    let mut app = pulser_app();
    app.apply_action(Action::Marker(6659));
    app.apply_action(Action::PeakInfoAtMarker);
    assert_net_area(&app, PULSER_AREA, 0.01);
    assert_eq!(peak_info(&app).background, 0.0, "the background is zero");
    assert!(
        app.active_spectrum()
            .is_some_and(|spectrum| spectrum.rois.at(6659).is_none()),
        "Peak Info without a region marks nothing"
    );
}

#[test]
fn mark_peak_on_a_wide_peak_still_measures_its_area() {
    let (mut app, area) = wide_app();
    app.apply_action(Action::Marker(500));
    app.apply_action(Action::MarkPeak);
    app.apply_action(Action::PeakInfoAtMarker);
    assert_net_area(&app, area, 0.03);
}

// A peak 4 channels wide, with the marker on its centre, is where the old
// rules went wrong without the peak sitting on a single channel: both drew a
// half-width of 6 (1.5 FWHM), so the three background channels at each end
// lay 4 to 6 channels from the centre, still on the peak's flanks, and the net
// area came out about 8 % low. The tolerance here is tighter than that.

#[test]
fn mark_peak_on_a_four_channel_peak_measures_all_of_it() {
    let (mut app, area) = gaussian_app(4.0);
    app.apply_action(Action::Marker(500));
    app.apply_action(Action::MarkPeak);
    app.apply_action(Action::PeakInfoAtMarker);
    assert_net_area(&app, area, 0.02);
}

#[test]
fn peak_info_without_a_region_on_a_four_channel_peak_measures_all_of_it() {
    let (mut app, area) = gaussian_app(4.0);
    app.apply_action(Action::Marker(500));
    app.apply_action(Action::PeakInfoAtMarker);
    assert_net_area(&app, area, 0.02);
}

#[test]
fn peak_info_without_a_region_on_a_wide_peak_still_measures_its_area() {
    let (mut app, area) = wide_app();
    app.apply_action(Action::Marker(500));
    app.apply_action(Action::PeakInfoAtMarker);
    assert_net_area(&app, area, 0.03);
}
