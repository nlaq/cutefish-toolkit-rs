#include "cutefish-toolkit/src/animation.rs.h"

#include <chrono>
#include <functional>
#include <memory>

namespace cutefish_rs_animation {

namespace ui = cutefish::ui;

std::unique_ptr<Animation> animation_new(Window& window) { return std::make_unique<Animation>(&window); }
void animation_set_duration(Animation& a, int64_t ms) { a.setDuration(std::chrono::milliseconds(ms)); }
void animation_set_easing(Animation& a, int32_t e) { a.setEasing(static_cast<ui::Animation::Easing>(e)); }
void animation_set_loops(Animation& a, int32_t loops) { a.setLoops(loops); }
void animation_set_alternating(Animation& a, bool b) { a.setAlternating(b); }
void animation_start(Animation& a) { a.start(); }
void animation_stop(Animation& a) { a.stop(); }
void animation_pause(Animation& a) { a.pause(); }
void animation_resume(Animation& a) { a.resume(); }
bool animation_is_running(const Animation& a) { return a.isRunning(); }
void animation_on_update(Animation& a, rust::Box<F64Cb> cb)
{
    auto shared = std::make_shared<rust::Box<F64Cb>>(std::move(cb));
    a.onUpdate = [shared](double v) { call_f64(**shared, v); };
}
void animation_on_finished(Animation& a, rust::Box<UnitCb> cb)
{
    auto shared = std::make_shared<rust::Box<UnitCb>>(std::move(cb));
    a.onFinished = [shared]() { call_unit(**shared); };
}

} // namespace cutefish_rs_animation
