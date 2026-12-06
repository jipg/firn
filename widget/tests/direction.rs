//! Tests for the layout [`Direction`].
use iced_widget::core::layout::{self, Direction, Layout};
use iced_widget::core::widget;
use iced_widget::core::{Never, Point, Rectangle, Size, Widget};
use iced_widget::{Theme, column, container, directionality, row, space};

const WINDOW: Size = Size::new(400.0, 300.0);

fn build(element: &mut impl Widget<Never, Theme, ()>) -> widget::Tree {
    let mut tree = widget::Tree::new(&*element);
    element.diff(&mut tree);
    element.layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, WINDOW));

    tree
}

/// Returns the bounds of the widget found by following the given child
/// indices from the root.
fn bounds(tree: &widget::Tree, path: &[usize]) -> Rectangle {
    let mut layout = Layout::of(tree);
    let mut tree = tree;

    for &index in path {
        let (child, child_tree) = layout.iter(&tree.children).nth(index).unwrap();

        layout = child;
        tree = child_tree;
    }

    layout.bounds()
}

fn boxes(direction: Direction) -> impl Widget<Never, Theme, ()> {
    directionality(
        direction,
        row![
            space().width(10).height(10),
            space().width(20).height(10),
            space().width(30).height(10),
        ]
        .spacing(5)
        .padding([0, 7])
        .width(200),
    )
}

#[test]
fn a_row_starts_on_the_right_from_right_to_left() {
    let mut ltr = boxes(Direction::LeftToRight);
    let ltr_tree = build(&mut ltr);

    assert_eq!(bounds(&ltr_tree, &[0]).x, 7.0);
    assert_eq!(bounds(&ltr_tree, &[1]).x, 22.0);
    assert_eq!(bounds(&ltr_tree, &[2]).x, 47.0);

    let mut rtl = boxes(Direction::RightToLeft);
    let rtl_tree = build(&mut rtl);

    // The first child sits at the right edge, after the padding of the start.
    assert_eq!(bounds(&rtl_tree, &[0]).x, 200.0 - 7.0 - 10.0);
    assert_eq!(bounds(&rtl_tree, &[1]).x, 200.0 - 22.0 - 20.0);
    assert_eq!(bounds(&rtl_tree, &[2]).x, 200.0 - 47.0 - 30.0);

    for index in 0..3 {
        assert_eq!(bounds(&rtl_tree, &[index]).y, bounds(&ltr_tree, &[index]).y);
    }
}

#[test]
fn an_alignment_to_the_left_aligns_to_the_start() {
    let mut content = directionality(
        Direction::RightToLeft,
        container(space().width(50).height(10))
            .width(300)
            .align_left(300),
    );
    let tree = build(&mut content);

    assert_eq!(
        bounds(&tree, &[0]),
        Rectangle::new(Point::new(250.0, 0.0), Size::new(50.0, 10.0))
    );
}

#[test]
fn a_directionality_inside_another_sets_its_own_direction() {
    let mut content = directionality(
        Direction::RightToLeft,
        row![
            space().width(10).height(10),
            directionality(
                Direction::LeftToRight,
                row![space().width(20).height(10), space().width(30).height(10)],
            ),
        ]
        .width(200),
    );
    let tree = build(&mut content);

    assert_eq!(tree.direction, Direction::RightToLeft);
    assert_eq!(tree.children[1].direction, Direction::LeftToRight);

    // The inner row is the second child of a right-to-left row, so it sits to
    // the left of the first; its own children go from left to right.
    assert_eq!(bounds(&tree, &[0]).x, 190.0);
    assert_eq!(bounds(&tree, &[1]).x, 140.0);
    assert_eq!(bounds(&tree, &[1, 0]).x, 140.0);
    assert_eq!(bounds(&tree, &[1, 1]).x, 160.0);
}

#[test]
fn a_change_of_direction_reaches_every_tree_below() {
    let mut rtl = boxes(Direction::RightToLeft);
    let mut tree = build(&mut rtl);

    assert!(
        tree.children
            .iter()
            .all(|child| child.direction.is_right_to_left())
    );

    let mut ltr = boxes(Direction::LeftToRight);
    ltr.diff(&mut tree);
    ltr.layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, WINDOW));

    assert!(
        tree.children
            .iter()
            .all(|child| !child.direction.is_right_to_left())
    );
    assert_eq!(bounds(&tree, &[0]).x, 7.0);
}

#[test]
fn a_tree_created_inside_a_direction_takes_it() {
    let mut tree = widget::Tree::empty();
    tree.direction = Direction::RightToLeft;

    let mut children: [iced_widget::Column<iced_widget::core::Element<'_, Never, Theme, ()>>; 2] =
        [column![space()], column![space(), space()]];
    tree.diff_children(&mut children);

    assert!(
        tree.children
            .iter()
            .all(|child| child.direction.is_right_to_left())
    );
    assert!(
        tree.children[1]
            .children
            .iter()
            .all(|child| child.direction.is_right_to_left())
    );
}

mod rendered {
    //! Tests that draw widgets laid out from right to left.
    use iced_test::Simulator;
    use iced_test::simulator::click;
    use iced_widget::core::layout::Direction;
    use iced_widget::core::{Length::Fill, Point, Settings, Size, Theme, Widget};
    use iced_widget::scrollable::{self, Scrollbar};
    use iced_widget::{
        Renderer, button, directionality, progress_bar, row, slider, space, text, toggler,
    };

    const SCREEN: Size = Size::new(400.0, 100.0);

    fn simulate<'a, M: 'a>(
        element: impl Widget<M, Theme, Renderer> + 'a,
    ) -> Simulator<'a, M, Theme, Renderer> {
        Simulator::with_size(Settings::default(), SCREEN, element)
    }

    /// The pixels of a drawing, as rows of RGBA values.
    struct Pixels {
        width: usize,
        height: usize,
        rgba: Vec<[u8; 4]>,
        scale: f32,
    }

    impl Pixels {
        fn of<'a, M: 'a>(simulator: &mut Simulator<'a, M, Theme, Renderer>) -> Self {
            let snapshot = simulator.snapshot(&Theme::Light).expect("a snapshot");
            let screenshot = snapshot.screenshot();

            Self {
                width: screenshot.size.width as usize,
                height: screenshot.size.height as usize,
                rgba: screenshot
                    .rgba
                    .chunks_exact(4)
                    .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
                    .collect(),
                scale: screenshot.scale_factor,
            }
        }

        fn at(&self, x: usize, y: usize) -> [u8; 4] {
            self.rgba[y * self.width + x]
        }

        /// The leftmost and rightmost columns, in logical pixels, holding a
        /// pixel that differs from the background.
        fn ink(&self) -> (f32, f32) {
            let background = self.at(0, 0);
            let columns: Vec<usize> = (0..self.width)
                .filter(|&x| (0..self.height).any(|y| self.at(x, y) != background))
                .collect();

            (
                *columns.first().expect("some ink") as f32 / self.scale,
                *columns.last().expect("some ink") as f32 / self.scale,
            )
        }

        /// Whether these pixels are the other pixels seen in a mirror, and
        /// differ from them.
        fn mirrors(&self, other: &Self) -> bool {
            let differs = self.rgba != other.rgba;

            let mismatched = (0..self.height)
                .flat_map(|y| (0..self.width).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let a = self.at(x, y);
                    let b = other.at(self.width - 1 - x, y);

                    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 8)
                })
                .count();

            differs && mismatched == 0
        }
    }

    fn drawn<'a>(direction: Direction, content: impl Widget<(), Theme, Renderer> + 'a) -> Pixels {
        Pixels::of(&mut simulate(directionality(direction, content)))
    }

    #[test]
    fn text_starts_on_the_right() {
        let (_, ltr_end) = drawn(Direction::LeftToRight, text("Start").width(Fill)).ink();
        let (rtl_start, _) = drawn(Direction::RightToLeft, text("Start").width(Fill)).ink();

        assert!(ltr_end < SCREEN.width / 2.0, "ends at {ltr_end}");
        assert!(rtl_start > SCREEN.width / 2.0, "starts at {rtl_start}");
    }

    #[test]
    fn a_progress_bar_fills_from_the_right() {
        let bar = || progress_bar(0.0..=1.0, 0.25);

        assert!(
            drawn(Direction::RightToLeft, bar()).mirrors(&drawn(Direction::LeftToRight, bar()))
        );
    }

    #[test]
    fn a_slider_fills_from_the_right() {
        let slider = || slider(0.0..=100.0, 30.0, |_| ());

        assert!(
            drawn(Direction::RightToLeft, slider())
                .mirrors(&drawn(Direction::LeftToRight, slider()))
        );
    }

    #[test]
    fn a_slider_takes_its_value_from_the_right() {
        let mut simulator = simulate(directionality(
            Direction::RightToLeft,
            slider(0.0..=100.0, 50.0, |value: f64| value).width(Fill),
        ));

        simulator.point_at(Point::new(1.0, 8.0));
        let _ = simulator.simulate(click());

        assert_eq!(simulator.drain().last(), Some(100.0));
    }

    #[test]
    fn a_toggle_that_is_on_sits_at_the_left() {
        let toggler = || iced_widget::container(toggler(true).on_toggle(|_| ())).width(Fill);

        assert!(
            drawn(Direction::RightToLeft, toggler())
                .mirrors(&drawn(Direction::LeftToRight, toggler()))
        );
    }

    #[test]
    fn a_vertical_scrollbar_sits_at_the_left() {
        let scrollable = || {
            iced_widget::scrollable(space().height(1000))
                .width(Fill)
                .height(Fill)
        };

        assert!(
            drawn(Direction::RightToLeft, scrollable())
                .mirrors(&drawn(Direction::LeftToRight, scrollable()))
        );
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Pressed {
        First,
        Last,
    }

    #[test]
    fn a_horizontal_scrollable_shows_its_start_on_the_right() {
        let content = |direction| {
            directionality(
                direction,
                iced_widget::scrollable(row![
                    button("First").on_press(Pressed::First).width(100),
                    space().width(1000),
                    button("Last").on_press(Pressed::Last).width(100),
                ])
                .direction(scrollable::Direction::Horizontal(Scrollbar::default()))
                .width(Fill)
                .height(Fill),
            )
        };

        // A frame places the content where its anchor says, as the first frame
        // of a window does.
        let mut ltr = simulate(content(Direction::LeftToRight));
        ltr.draw(&Theme::Light);
        ltr.point_at(Point::new(50.0, 10.0));
        let _ = ltr.simulate(click());

        let mut rtl = simulate(content(Direction::RightToLeft));
        rtl.draw(&Theme::Light);
        rtl.point_at(Point::new(SCREEN.width - 50.0, 10.0));
        let _ = rtl.simulate(click());

        assert_eq!(ltr.drain().collect::<Vec<_>>(), [Pressed::First]);
        assert_eq!(rtl.drain().collect::<Vec<_>>(), [Pressed::First]);
    }
}
