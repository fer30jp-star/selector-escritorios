import QtQuick
// Los valores de PlasmaCore.Types que usan los widgets (mismos números que Plasma)
QtObject {
    enum FormFactor { Planar, MediaCenter, Horizontal, Vertical, Application }
    enum Location { Floating, Desktop, FullScreen, TopEdge, BottomEdge, LeftEdge, RightEdge }
    enum BackgroundHints { NoBackground = 0, StandardBackground = 1, TranslucentBackground = 2, ShadowBackground = 4 }
}
