#include "cutefish-toolkit/src/progress_shim.h"

namespace cutefish_rs_progress {

namespace ui = cutefish::ui;

namespace {
template<typename T>
T* as(View& view)
{
    return dynamic_cast<T*>(&view);
}
} // namespace

std::unique_ptr<View> progress_bar_new() { return std::make_unique<ui::ProgressBar>(); }

void progress_bar_set_value(View& view, double value)
{
    if (auto* bar = as<ui::ProgressBar>(view))
        bar->setValue(value);
}

void progress_bar_set_indeterminate(View& view, bool indeterminate)
{
    if (auto* bar = as<ui::ProgressBar>(view))
        bar->setIndeterminate(indeterminate);
}

std::unique_ptr<View> busy_indicator_new() { return std::make_unique<ui::BusyIndicator>(); }

void busy_indicator_set_running(View& view, bool running)
{
    if (auto* indicator = as<ui::BusyIndicator>(view))
        indicator->setRunning(running);
}

void busy_indicator_set_duration_ms(View& view, int64_t milliseconds)
{
    if (auto* indicator = as<ui::BusyIndicator>(view))
        indicator->setDuration(std::chrono::milliseconds(milliseconds));
}

} // namespace cutefish_rs_progress
