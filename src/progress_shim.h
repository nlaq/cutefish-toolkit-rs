#pragma once

#include <chrono>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/progress_bar.h"
#include "ui/view.h"

namespace cutefish_rs_progress {

using cutefish::ui::View;

std::unique_ptr<View> progress_bar_new();
void progress_bar_set_value(View& view, double value);
void progress_bar_set_indeterminate(View& view, bool indeterminate);

std::unique_ptr<View> busy_indicator_new();
void busy_indicator_set_running(View& view, bool running);
void busy_indicator_set_duration_ms(View& view, int64_t milliseconds);

} // namespace cutefish_rs_progress
