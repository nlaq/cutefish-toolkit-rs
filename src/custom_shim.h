#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>

#include "rust/cxx.h"
#include "ui/drag.h"
#include "ui/view.h"

namespace cutefish_rs_custom {

using cutefish::ui::DropOffer;
using cutefish::ui::View;

struct ViewImpl;
struct DropDataCb;

// A view whose virtual functions call `impl`.
std::unique_ptr<View> make_custom_view(rust::Box<ViewImpl> impl);
void custom_set_accepts_pointer(View&, bool);
void custom_set_accepts_focus(View&, bool);
void custom_set_accepts_text_input(View&, bool);
void custom_update_text_input(View&);

rust::Vec<rust::String> offer_mime_types(const DropOffer&);
uint32_t offer_source_actions(const DropOffer&);
uint32_t offer_action(const DropOffer&);
void offer_read(const DropOffer&, rust::Str mime_type, rust::Box<DropDataCb> done);

} // namespace cutefish_rs_custom
