//! Word's own names for commands this ribbon already runs. Each button sits in the tab and group
//! Word uses. The label is the Word name, so a reader finds the same control Word shows.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::Button;
use craft::ui::contract::{Gap, Props as _, Show as _, ShowContainer as _};
use craft::ui::layout_components::Stack;
use craft::ui::menu::MenuItem;
use serde_json::json;

use super::common::menu_button;
use super::WordApp;

fn button(ui: &mut egui::Ui, label: &'static str, id: &'static str) {
    Button::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
}

fn button_params(ui: &mut egui::Ui, label: &'static str, id: &'static str, params: serde_json::Value) {
    Button::command(CommandRef::with_params(id, params)).label(tl!(label).to_string()).show(ui);
}

/// Insert › Illustrations: 3D Models and Screenshot.
pub(super) fn insert_illustrations(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button(ui, "3D Models", "insert.model3d");
        button(ui, "Screenshot", "insert.screenshot");
        button(ui, "Online Videos...", "insert.video");
        button(ui, "eSignature fields", "insert.signatureLine");
    });
}

/// Layout › Paragraph: the indent and spacing controls under Word's names.
pub(super) fn layout_paragraph(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button_params(ui, "Indent Left", "para.indents", json!({"left": 36.0}));
        button_params(ui, "Indent Right", "para.indents", json!({"right": 36.0}));
        button_params(ui, "Spacing Before", "para.spacing", json!({"before": 12.0}));
        button_params(ui, "Spacing After", "para.spacing", json!({"after": 8.0}));
    });
}

/// References › Citations & Bibliography and Footnotes.
pub(super) fn references_citations(ui: &mut egui::Ui) {
    let face = Button::new(tl!("Style").to_string());
    menu_button(ui, face, tl!("Style").to_string(), Some("references.citationStyle"), |ui, _| {
        for style in ["APA", "MLA", "Chicago"] {
            MenuItem::command(CommandRef::with_params("references.citationStyle", json!({"style": style})))
                .label(tl!(style).to_string())
                .show(ui);
        }
    });
}

pub(super) fn references_footnotes(ui: &mut egui::Ui) {
    button(ui, "Footnote and Endnote Dialog...", "references.noteOptions");
}

/// Mailings › Preview Results: Word's record buttons.
pub(super) fn mailings_preview(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button(ui, "First", "mailings.first");
        button(ui, "Previous", "mailings.previous");
        button(ui, "Next", "mailings.next");
        button(ui, "Last", "mailings.last");
        button(ui, "Update Labels", "mailings.updateLabels");
    });
}

/// Review › Protect and Tracking.
pub(super) fn review_protect(ui: &mut egui::Ui) {
    button(ui, "Protect", "review.restrict");
}

pub(super) fn review_tracking(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button(ui, "Show Markup", "review.showMarkup");
        button_params(ui, "Filter All Markup", "review.showMarkup", json!({"value": true}));
        button(ui, "Change Tracking Options...", "review.trackingOptions");
        button(ui, "Tracking", "review.trackingOptions");
        let face = Button::new(tl!("Display for Review").to_string());
        menu_button(ui, face, tl!("Display for Review").to_string(), Some("review.markup"), |ui, _| {
            MenuItem::command(CommandRef::with_params("review.markup", json!({"value": "all"})))
                .label(tl!("All Markup").to_string())
                .show(ui);
            MenuItem::command(CommandRef::with_params("review.markup", json!({"value": "noMarkup"})))
                .label(tl!("No Markup").to_string())
                .show(ui);
        });
    });
}

/// View › Window and Zoom names Word uses, plus Properties (View › SharePoint in the catalog).
pub(super) fn view_window(ui: &mut egui::Ui) {
    // New Window, Arrange All and Switch Windows are already on this group. A second copy of
    // each one pushed Reset Window Position into the overflow, so the name was not on the ribbon.
    button(ui, "Reset Window Position", "view.resetWindow");
}

pub(super) fn view_sharepoint(row: &mut RibbonRow<'_>, _app: &mut WordApp) {
    row.group(RibbonGroup::new("view.sharepoint", tl!("SharePoint").to_string(), IconId::new("properties").into()), |ui| {
        button(ui, "Properties", "file.properties");
    });
}

/// Table Layout › Rows & Columns and Cell Size.
pub(super) fn table_rows(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button(ui, "Insert Row Above", "table.insertRowAbove");
        button(ui, "Insert Row Below", "table.insertRowBelow");
        button(ui, "Insert Column Left", "table.insertColumnLeft");
        button(ui, "Insert Column Right", "table.insertColumnRight");
        let face = Button::new(tl!("Insert Cells...").to_string());
        menu_button(ui, face, tl!("Insert Cells...").to_string(), Some("table.insertRowAbove"), |ui, _| {
            MenuItem::command(CommandRef::new("table.insertColumnLeft")).label(tl!("Shift Cells Right").to_string()).show(ui);
            MenuItem::command(CommandRef::new("table.insertRowAbove")).label(tl!("Shift Cells Down").to_string()).show(ui);
            MenuItem::command(CommandRef::new("table.insertRowAbove")).label(tl!("Insert Entire Row").to_string()).show(ui);
            MenuItem::command(CommandRef::new("table.insertColumnLeft")).label(tl!("Insert Entire Column").to_string()).show(ui);
        });
    });
}

pub(super) fn table_cell_size(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button_params(ui, "Table Row Height", "table.rowHeight", json!({"height": 20.0, "rule": "atLeast"}));
        button_params(ui, "Table Column Width", "table.columnWidth", json!({"width": 72.0}));
    });
}

/// Table Design › Borders: the four pen controls from the waiting border work, on `table.borders`.
pub(super) fn table_border_pen(ui: &mut egui::Ui) {
    let styles = [
        ("Single", "single"),
        ("Double", "double"),
        ("Dotted", "dotted"),
        ("Dashed", "dashed"),
        ("Thick", "thick"),
        ("Triple", "triple"),
        ("Wave", "wave"),
    ];
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        for label in ["Border Styles", "Pen Style"] {
            let face = Button::new(tl!(label).to_string()).icon(IconId::new("borders"));
            menu_button(ui, face, tl!(label).to_string(), Some("table.borders"), |ui, _| {
                for (name, style) in styles {
                    MenuItem::command(CommandRef::with_params("table.borders", json!({"kind": "all", "style": style})))
                        .label(tl!(name).to_string())
                        .show(ui);
                }
            });
        }
        let face = Button::new(tl!("Pen Weight").to_string()).icon(IconId::new("borders"));
        menu_button(ui, face, tl!("Pen Weight").to_string(), Some("table.borders"), |ui, _| {
            for (name, width) in [("½ pt", 0.5), ("1 pt", 1.0), ("1½ pt", 1.5), ("2¼ pt", 2.25), ("3 pt", 3.0)] {
                MenuItem::command(CommandRef::with_params("table.borders", json!({"kind": "all", "width": width})))
                    .label(tl!(name).to_string())
                    .show(ui);
            }
        });
        let face = Button::new(tl!("Pen Color").to_string()).icon(IconId::new("pen"));
        menu_button(ui, face, tl!("Pen Color").to_string(), Some("table.borders"), |ui, _| {
            for (name, color) in [("Black", "000000"), ("Blue", "2E75B6"), ("Red", "C00000"), ("Green", "548235")] {
                MenuItem::command(CommandRef::with_params("table.borders", json!({"kind": "all", "color": color})))
                    .label(tl!(name).to_string())
                    .show(ui);
            }
        });
    });
}

/// Picture Format › Adjust, Picture Styles, Arrange and Size.
pub(super) fn picture_adjust(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button(ui, "Remove Background", "picture.removeBackground");
        button_params(ui, "Artistic Effects", "picture.effects", json!({"effect": "blur"}));
        let face = Button::new(tl!("Picture Effects").to_string());
        menu_button(ui, face, tl!("Picture Effects").to_string(), Some("picture.effects"), |ui, _| {
            for (label, effect) in [("Shadow", "shadow"), ("Reflection", "reflection"), ("Glow", "glow"), ("Soft Edges", "softEdges"), ("Bevel", "bevel")] {
                MenuItem::command(CommandRef::with_params("picture.effects", json!({"effect": effect})))
                    .label(tl!(label).to_string())
                    .show(ui);
            }
        });
        button(ui, "Compress Pictures...", "picture.compress");
        button(ui, "Change Picture", "picture.change");
        button(ui, "Reset Picture", "picture.reset");
    });
}

pub(super) fn picture_styles(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button_params(ui, "PictureStylesGallery", "picture.style", json!({"style": "simpleFrame"}));
        button(ui, "Picture Border", "picture.border");
        button(ui, "Picture...", "view.formatShapePane");
        let face = Button::new(tl!("Picture Layout").to_string());
        menu_button(ui, face, tl!("Picture Layout").to_string(), Some("picture.layout"), |ui, _| {
            for (label, layout) in [("Basic List", "basicList"), ("Process", "process"), ("Cycle", "cycle"), ("Hierarchy", "hierarchy")] {
                MenuItem::command(CommandRef::with_params("picture.layout", json!({"layout": layout})))
                    .label(tl!(label).to_string())
                    .show(ui);
            }
        });
    });
}

pub(super) fn picture_arrange(ui: &mut egui::Ui) {
    arrange_names(ui);
}

pub(super) fn picture_size(ui: &mut egui::Ui) {
    // Height and width are the Size fields. A bare picture.size call keeps the current size, so it
    // must not be a button of its own.
    button(ui, "Size and Position", "view.formatShapePane");
}

fn arrange_names(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        button(ui, "Bring Forward", "arrange.bringForward");
        button(ui, "Send Backward", "arrange.sendBackward");
        button(ui, "Selection Pane...", "arrange.selectionPane");
    });
}

/// Shape Format groups for the Word names that are not already on a button there.
fn shape_style_menu(ui: &mut egui::Ui, label: &'static str) {
    let face = Button::new(tl!(label).to_string());
    menu_button(ui, face, tl!(label).to_string(), Some("shape.style"), |ui, _| {
        for (name, style) in [("Subtle", "subtle"), ("Moderate", "moderate"), ("Intense", "intense")] {
            MenuItem::command(CommandRef::with_params("shape.style", json!({"style": style})))
                .label(tl!(name).to_string())
                .show(ui);
        }
    });
}

pub(super) fn shape_styles(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        shape_style_menu(ui, "Quick Styles");
        shape_style_menu(ui, "ShapeStylesGallery");
        button(ui, "Format Object...", "view.formatShapePane");
        button(ui, "Size and Position", "view.formatShapePane");
    });
}

pub(super) fn shape_insert(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        let face = Button::new(tl!("ShapesInsertGallery").to_string()).icon(IconId::new("shapes"));
        menu_button(ui, face, tl!("ShapesInsertGallery").to_string(), Some("insert.shape"), |ui, _| {
            for (name, kind) in [("Rectangle", "rectangle"), ("Oval", "ellipse"), ("Triangle", "triangle")] {
                MenuItem::command(CommandRef::with_params("insert.shape", json!({"kind": kind})))
                    .label(tl!(name).to_string())
                    .show(ui);
            }
        });
        button(ui, "Draw Text Box", "insert.textBox");
        let face = Button::new(tl!("Edit Shape").to_string()).icon(IconId::new("shapes"));
        menu_button(ui, face, tl!("Edit Shape").to_string(), Some("shape.change"), |ui, _| {
            for (name, kind) in [("Rectangle", "rectangle"), ("Oval", "ellipse"), ("Triangle", "triangle")] {
                MenuItem::command(CommandRef::with_params("shape.change", json!({"kind": kind})))
                    .label(tl!(name).to_string())
                    .show(ui);
            }
            MenuItem::command(CommandRef::new("shape.editPoints")).label(tl!("Edit Points").to_string()).show(ui);
        });
    });
}

pub(super) fn shape_arrange(ui: &mut egui::Ui) {
    arrange_names(ui);
}

/// Chart Design › Chart Layouts and Data.
pub(super) fn chart_layouts(ui: &mut egui::Ui) {
    let face = Button::new(tl!("Add Chart Element").to_string()).icon(IconId::new("chartTitle"));
    menu_button(ui, face, tl!("Add Chart Element").to_string(), Some("chart.title"), |ui, _| {
        MenuItem::command(CommandRef::with_params("chart.title", json!({"text": "Chart Title"})))
            .label(tl!("Chart Title").to_string())
            .show(ui);
        MenuItem::command(CommandRef::with_params("chart.legend", json!({"pos": "right"})))
            .label(tl!("Legend").to_string())
            .show(ui);
        MenuItem::command(CommandRef::with_params("chart.dataLabels", json!({"on": true})))
            .label(tl!("Data Labels").to_string())
            .show(ui);
    });
    let face = Button::new(tl!("Quick Layout").to_string()).icon(IconId::new("chartTitle"));
    menu_button(ui, face, tl!("Quick Layout").to_string(), Some("chart.quickLayout"), |ui, _| {
        for (label, layout) in [("Title and Legend", "titleLegend"), ("Title and Labels", "titleLabels"), ("Clean", "clean")] {
            MenuItem::command(CommandRef::with_params("chart.quickLayout", json!({"layout": layout})))
                .label(tl!(label).to_string())
                .show(ui);
        }
    });
}

pub(super) fn chart_styles(ui: &mut egui::Ui) {
    let face = Button::new(tl!("Change Colors").to_string()).icon(IconId::new("chart"));
    menu_button(ui, face, tl!("Change Colors").to_string(), Some("chart.changeColors"), |ui, _| {
        for (label, palette) in [("Colorful", "colorful"), ("Monochrome", "monochrome")] {
            MenuItem::command(CommandRef::with_params("chart.changeColors", json!({"palette": palette})))
                .label(tl!(label).to_string())
                .show(ui);
        }
    });
    let face = Button::new(tl!("ChartStylesGallery").to_string()).icon(IconId::new("chart"));
    menu_button(ui, face, tl!("ChartStylesGallery").to_string(), Some("chart.changeColors"), |ui, _| {
        MenuItem::command(CommandRef::with_params("chart.changeColors", json!({"palette": "colorful"})))
            .label(tl!("Colorful").to_string())
            .show(ui);
        MenuItem::command(CommandRef::with_params("chart.changeColors", json!({"palette": "monochrome"})))
            .label(tl!("Monochrome").to_string())
            .show(ui);
        MenuItem::command(CommandRef::with_params("chart.quickLayout", json!({"layout": "titleLegend"})))
            .label(tl!("Title and Legend").to_string())
            .show(ui);
        MenuItem::command(CommandRef::with_params("chart.quickLayout", json!({"layout": "clean"})))
            .label(tl!("Clean").to_string())
            .show(ui);
    });
}

pub(super) fn chart_data(ui: &mut egui::Ui) {
    button(ui, "Select Data...", "chart.editData");
    button_params(ui, "Switch Row/Column", "chart.editData", json!({"swap": true}));
    button_params(ui, "Refresh Data", "chart.editData", json!({"refresh": true}));
}

/// Equation › Tools, Conversions and Structures under Word's names.
pub(crate) fn equation_tools(ui: &mut egui::Ui) {
    // Ink recognition is an OS service. The button inserts an equation the document can edit.
    button(ui, "Ink Equation", "insert.equation");
    button_params(ui, "Equation Options...", "equation.options", json!({"wrapIndent": 72.0}));
    button(ui, "Display", "equation.display");
    button_params(ui, "Justification", "equation.justify", json!({"jc": "center"}));
}

pub(crate) fn equation_text(ui: &mut egui::Ui) {
    button(ui, "Text", "equation.normalText");
}

pub(crate) fn equation_structures(ui: &mut egui::Ui) {
    Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
        for (label, latex) in [
            ("Fraction", r"\frac{a}{b}"),
            ("Script", "a^b"),
            ("Radical", r"\sqrt{a}"),
            ("Integral", r"\int a"),
            ("Large Operator", r"\sum a"),
            ("Bracket", "(a)"),
            ("Function", r"\sin a"),
            ("Accent", r"\hat{a}"),
            ("Limit and Log", r"\lim a"),
            ("Operator", "+"),
            ("Matrix", r"\matrix{a&b\\c&d}"),
        ] {
            button_params(ui, label, "equation.insertStructure", json!({"latex": latex}));
        }
    });
}

/// The Format tab Word shows for a chart: shape, text and arrange commands already in the program.
pub(super) fn chart_format(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    row.group(RibbonGroup::new("format.selection", tl!("Current Selection").to_string(), IconId::new("chart").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            let face = Button::new(tl!("Chart Elements").to_string());
            menu_button(ui, face, tl!("Chart Elements").to_string(), Some("chart.title"), |ui, _| {
                MenuItem::command(CommandRef::with_params("chart.title", json!({"text": "Chart Title"}))).label(tl!("Chart Title").to_string()).show(ui);
                MenuItem::command(CommandRef::with_params("chart.legend", json!({"pos": "right"}))).label(tl!("Legend").to_string()).show(ui);
                MenuItem::command(CommandRef::with_params("chart.dataLabels", json!({"on": true}))).label(tl!("Data Labels").to_string()).show(ui);
            });
            let face = Button::new(tl!("Format Selection").to_string());
            menu_button(ui, face, tl!("Format Selection").to_string(), Some("view.formatShapePane"), |ui, _| {
                MenuItem::command(CommandRef::new("chart.axis")).label(tl!("Format Axis").to_string()).show(ui);
                MenuItem::command(CommandRef::new("chart.series")).label(tl!("Format Series").to_string()).show(ui);
                MenuItem::command(CommandRef::new("view.formatShapePane")).label(tl!("Format Shape").to_string()).show(ui);
            });
            button(ui, "Reset to Match Style", "chart.resetStyle");
        });
    });
    row.group(RibbonGroup::new("format.insertShapes", tl!("Insert Shapes").to_string(), IconId::new("shapes").into()), |ui| {
        shape_insert(ui);
        let face = Button::new(tl!("Change Shape").to_string()).icon(IconId::new("shapes"));
        menu_button(ui, face, tl!("Change Shape").to_string(), Some("shape.change"), |ui, _| {
            for (name, kind) in [("Rectangle", "rectangle"), ("Oval", "ellipse"), ("Triangle", "triangle")] {
                MenuItem::command(CommandRef::with_params("shape.change", json!({"kind": kind}))).label(tl!(name).to_string()).show(ui);
            }
        });
    });
    row.group(RibbonGroup::new("format.shapeStyles", tl!("Shape Styles").to_string(), IconId::new("shapeEffects").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button_params(ui, "Shape Fill", "chart.series", json!({"fill": "C00000"}));
            button_params(ui, "Shape Outline", "chart.series", json!({"line": 2.25}));
            button_params(ui, "Shape Effects", "chart.changeColors", json!({"palette": "monochrome"}));
            shape_style_menu(ui, "Quick Styles");
            shape_style_menu(ui, "ShapeStylesGallery");
            button(ui, "Format Object...", "view.formatShapePane");
            button(ui, "Size and Position", "view.formatShapePane");
            button_params(ui, "Format Text Effects...", "format.textEffects", json!({"fill": "1F4E79", "outline": "2F5496"}));
        });
    });
    row.group(RibbonGroup::new("format.wordart", tl!("WordArt Styles").to_string(), IconId::new("wordArt").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button_params(ui, "Text Fill", "wordArt.textFill", json!({"fill": "000000"}));
            button_params(ui, "Text Outline", "wordArt.textOutline", json!({"outline": "000000"}));
            button_params(ui, "Text Effects", "format.textEffects", json!({"fill": "1F4E79"}));
        });
    });
    super::charts::graphic_size(row, app);
    row.group(RibbonGroup::new("format.arrange", tl!("Arrange").to_string(), IconId::new("position").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button(ui, "Position", "arrange.position");
            button_params(ui, "Wrap Text", "arrange.wrap", json!({"wrap": "square"}));
            button(ui, "Bring Forward", "arrange.bringForward");
            button(ui, "Send Backward", "arrange.sendBackward");
            button_params(ui, "Align", "arrange.align", json!({"value": "left"}));
            // A chart on its own cannot be grouped. The menu stays clickable, and Group runs when
            // two floating pictures or shapes are selected with it.
            let face = Button::new(tl!("Group").to_string()).icon(IconId::new("group"));
            menu_button(ui, face, tl!("Group").to_string(), None, |ui, _| {
                MenuItem::command(CommandRef::new("arrange.group")).label(tl!("Group").to_string()).show(ui);
                MenuItem::command(CommandRef::new("arrange.ungroup")).label(tl!("Ungroup").to_string()).show(ui);
            });
            button_params(ui, "Rotate", "arrange.rotate", json!({"direction": "right"}));
            button(ui, "Selection Pane...", "arrange.selectionPane");
        });
    });
    row.group(RibbonGroup::new("format.alt", tl!("Accessibility").to_string(), IconId::new("accessibility").into()), |ui| {
        button(ui, "Alt Text", "view.altTextPane");
    });
}

/// Header & Footer tab, in Word's groups, using the header commands already in the program.
pub(super) fn header_footer(row: &mut RibbonRow<'_>, _app: &mut WordApp) {
    row.group(RibbonGroup::new("hf.header", tl!("Header & Footer").to_string(), IconId::new("header").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button(ui, "Header", "insert.header");
            button(ui, "Footer", "insert.footer");
            button(ui, "Page Number", "insert.pageNumber");
        });
    });
    row.group(RibbonGroup::new("hf.insert", tl!("Insert").to_string(), IconId::new("quickParts").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button(ui, "Date & Time...", "insert.dateTime");
            button_params(ui, "Document Info", "insert.docProperty", json!({"name": "Title"}));
            button_params(ui, "Quick Parts", "insert.quickParts", json!({"insertFirst": true}));
            button(ui, "Pictures...", "insert.picture");
            button(ui, "Online Pictures...", "insert.onlinePicture");
        });
    });
    row.group(RibbonGroup::new("hf.nav", tl!("Navigation").to_string(), IconId::new("header").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button(ui, "Go to Header", "insert.editHeader");
            button(ui, "Go to Footer", "insert.editFooter");
            button(ui, "Previous", "hf.previous");
            button(ui, "Next", "hf.next");
            button(ui, "Link to Previous", "layout.linkToPrevious");
        });
    });
    row.group(RibbonGroup::new("hf.options", tl!("Options").to_string(), IconId::new("header").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button(ui, "Different First Page", "layout.differentFirstPage");
            button(ui, "Different Odd & Even Pages", "layout.differentOddEven");
            button(ui, "Show Document Text", "view.showDocumentText");
        });
    });
    row.group(RibbonGroup::new("hf.position", tl!("Position").to_string(), IconId::new("header").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            button_params(ui, "Header Position from Top", "hf.position", json!({"header": 72.0}));
            button_params(ui, "Footer Position from Bottom", "hf.position", json!({"footer": 72.0}));
            let face = Button::new(tl!("Insert Alignment Tab").to_string());
            menu_button(ui, face, tl!("Insert Alignment Tab").to_string(), Some("para.tabs"), |ui, _| {
                for (label, align, pos) in [("Left", "left", 0.0), ("Center", "center", 252.0), ("Right", "right", 468.0)] {
                    MenuItem::command(CommandRef::with_params("para.tabs", json!({"set": [{"pos": pos, "align": align}]})))
                        .label(tl!(label).to_string())
                        .show(ui);
                }
            });
        });
    });
    row.group(RibbonGroup::new("hf.close", tl!("Close").to_string(), IconId::new("close").into()), |ui| {
        button(ui, "Close Header and Footer", "insert.closeHeader");
    });
}
