#include "cutefish-toolkit/src/bubble.rs.h"

namespace cutefish_rs_bubble {

namespace ui = cutefish::ui;

namespace {

ui::BubbleShape shape(const BubbleData& d)
{
    ui::BubbleShape s;
    s.width = d.width;
    s.height = d.height;
    s.radius = d.radius;
    s.continuousCorners = d.continuous_corners;
    s.arrowEdge = static_cast<ui::BubbleShape::Edge>(d.arrow_edge);
    s.arrowPosition = d.arrow_position;
    s.arrowWidth = d.arrow_width;
    s.arrowLength = d.arrow_length;
    s.arrowTipRadius = d.arrow_tip_radius;
    s.arrowBaseRadius = d.arrow_base_radius;
    return s;
}

} // namespace

rust::Vec<double> bubble_body_rect(const BubbleData& d)
{
    ui::RectF r = shape(d).bodyRect();
    rust::Vec<double> v;
    for (double x : {r.x, r.y, r.width, r.height})
        v.push_back(x);
    return v;
}
bool bubble_arrow_visible(const BubbleData& d) { return shape(d).arrowVisible(); }
double bubble_minimum_edge_length(const BubbleData& d) { return shape(d).minimumEdgeLength(); }
std::unique_ptr<Path> bubble_path(const BubbleData& d) { return std::make_unique<Path>(shape(d).path()); }
bool uses_command_keys() { return ui::commandKeys(); }

} // namespace cutefish_rs_bubble
