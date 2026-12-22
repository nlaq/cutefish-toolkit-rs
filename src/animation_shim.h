#pragma once

#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/animation.h"
#include "ui/window.h"

namespace cutefish_rs_animation {

using cutefish::ui::Animation;
using cutefish::ui::Window;

struct UnitCb;
struct F64Cb;

std::unique_ptr<Animation> animation_new(Window& window);
void animation_set_duration(Animation&, int64_t milliseconds);
void animation_set_easing(Animation&, int32_t easing);
void animation_set_loops(Animation&, int32_t loops);
void animation_set_alternating(Animation&, bool);
void animation_start(Animation&);
void animation_stop(Animation&);
void animation_pause(Animation&);
void animation_resume(Animation&);
bool animation_is_running(const Animation&);
void animation_on_update(Animation&, rust::Box<F64Cb> cb);
void animation_on_finished(Animation&, rust::Box<UnitCb> cb);

} // namespace cutefish_rs_animation
