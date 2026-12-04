use crate::components::case_image::CaseImage;
use crate::components::material_icon::MaterialIcon;
use crate::components::modal::ModalDialog;
use crate::logic::algs::{display_algs, hidden_algs};
use crate::models::{DisplayAlg, TrainerCase, UserAlgState};
#[cfg(target_arch = "wasm32")]
use crate::services::storage::isFirefoxAndroid;
use std::collections::BTreeMap;
use std::rc::Rc;
use web_sys::{DragEvent, Element, HtmlTextAreaElement, PointerEvent};
use yew::prelude::*;

fn firefox_android_touch_drag() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        isFirefoxAndroid().unwrap_or(false)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[derive(Properties, PartialEq)]
struct AlgEditorRowProps {
    value: String,
    #[prop_or_default]
    placeholder: Option<AttrValue>,
    save_title: AttrValue,
    cancel_title: AttrValue,
    on_input: Callback<String>,
    on_save: Callback<()>,
    on_cancel: Callback<()>,
}

#[function_component(AlgEditorRow)]
fn alg_editor_row(props: &AlgEditorRowProps) -> Html {
    let oninput = {
        let on_input = props.on_input.clone();
        Callback::from(move |event: InputEvent| {
            on_input.emit(event.target_unchecked_into::<HtmlTextAreaElement>().value());
        })
    };
    let on_save = {
        let cb = props.on_save.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_cancel = {
        let cb = props.on_cancel.clone();
        Callback::from(move |_| cb.emit(()))
    };

    html! {
        <>
            <textarea
                class="algEditorInput"
                rows="2"
                placeholder={props.placeholder.clone()}
                value={props.value.clone()}
                {oninput}
            />
            <button
                class="algAction"
                title={props.save_title.clone()}
                onclick={on_save}
            >
                <MaterialIcon name="check" />
            </button>
            <button
                class="algAction"
                title={props.cancel_title.clone()}
                onclick={on_cancel}
            >
                <MaterialIcon name="close" />
            </button>
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct HintDialogProps {
    pub case: Option<TrainerCase>,
    pub custom_algs: BTreeMap<String, Vec<UserAlgState>>,
    pub cube_colors: Rc<BTreeMap<String, String>>,
    pub on_close: Callback<()>,
    pub on_prev: Callback<()>,
    pub on_next: Callback<()>,
    pub on_save_alg: Callback<(Option<String>, String)>,
    pub on_hide_alg: Callback<DisplayAlg>,
    pub on_delete_alg: Callback<String>,
    pub on_reorder_alg: Callback<(String, String)>,
    pub on_open_stats: Callback<()>,
}

#[function_component(HintDialog)]
pub fn hint_dialog(props: &HintDialogProps) -> Html {
    let alg_editor = use_state(|| None::<(Option<String>, String)>);
    let dragged_alg = use_state(String::new);
    let drag_over_alg = use_state(String::new);
    let show_hidden = use_state(|| false);
    let firefox_android_touch_drag = firefox_android_touch_drag();

    {
        let alg_editor = alg_editor.clone();
        let show_hidden = show_hidden.clone();
        let case_id = props
            .case
            .as_ref()
            .map(|c| c.case_id.clone())
            .unwrap_or_default();
        use_effect_with(case_id, move |_| {
            alg_editor.set(None);
            show_hidden.set(false);
            || ()
        });
    }

    let save_editor = {
        let alg_editor = alg_editor.clone();
        let on_save_alg = props.on_save_alg.clone();
        Callback::from(move |_| {
            if let Some((alg_id, value)) = (*alg_editor).clone() {
                if !value.trim().is_empty() {
                    on_save_alg.emit((alg_id, value));
                    alg_editor.set(None);
                }
            }
        })
    };

    let cancel_editor = {
        let alg_editor = alg_editor.clone();
        Callback::from(move |_| alg_editor.set(None))
    };

    let on_prev = {
        let cb = props.on_prev.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_next = {
        let cb = props.on_next.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_open_stats = {
        let cb = props.on_open_stats.clone();
        Callback::from(move |_| cb.emit(()))
    };

    html! {
        <ModalDialog id="hintWindow" class="colFlex" on_close={props.on_close.clone()}>
            if let Some(case) = props.case.as_ref() {
                <div class="borderedContainer rowFlex pad center hintCaseHeader" style="justify-content:space-between;">
                    <button class="abutton iconButton prevNext" onclick={on_prev} title="Previous case"><MaterialIcon name="arrow_back" /></button>
                    <b>{&case.name}</b>
                    <button class="abutton iconButton prevNext" onclick={on_next} title="Next case"><MaterialIcon name="arrow_forward" /></button>
                </div>
                <div class="borderedContainer colFlex center hintCaseImage" style="background-color:var(--secondary);">
                    if let Some(svg) = case.image_svg.as_ref() {
                        <CaseImage svg={svg.clone()} colors={props.cube_colors.clone()} style="width:16em;" />
                    }
                </div>
                <div class="borderedContainer rowFlex center pad hintCaseSetup">
                    <span style="flex-grow:1;">{case.setup.as_deref().unwrap_or("")}</span>
                    <button
                        class="abutton iconButton hintStatsButton"
                        onclick={on_open_stats}
                        title="View statistics"
                        aria-label="View statistics"
                    >
                        <MaterialIcon name="bar_chart" />
                    </button>
                </div>
                <div class="borderedContainer grow colFlex algList">
                    {for {
                        let mut items = display_algs(case, &props.custom_algs);
                        if *show_hidden {
                            items.extend(hidden_algs(case, &props.custom_algs));
                        }
                        items
                    }.into_iter().map(|item| {
                        let editing = alg_editor.as_ref().is_some_and(|(id, _)| id.as_deref() == Some(item.alg_id.as_str()));
                        let dragged_alg_start = dragged_alg.clone();
                        let dragged_alg_drop = dragged_alg.clone();
                        let dragged_alg_end = dragged_alg.clone();
                        let dragged_alg_pointer_down = dragged_alg.clone();
                        let dragged_alg_pointer_move = dragged_alg.clone();
                        let dragged_alg_pointer_up = dragged_alg.clone();
                        let dragged_alg_pointer_cancel = dragged_alg.clone();
                        let drag_over_alg_enter = drag_over_alg.clone();
                        let drag_over_alg_over = drag_over_alg.clone();
                        let drag_over_alg_leave = drag_over_alg.clone();
                        let drag_over_alg_drop = drag_over_alg.clone();
                        let drag_over_alg_pointer_move = drag_over_alg.clone();
                        let drag_over_alg_pointer_up = drag_over_alg.clone();
                        let drag_over_alg_pointer_cancel = drag_over_alg.clone();
                        let on_reorder_drop = props.on_reorder_alg.clone();
                        let on_reorder_pointer = props.on_reorder_alg.clone();
                        let on_hide_alg = props.on_hide_alg.clone();
                        let on_delete_alg = props.on_delete_alg.clone();
                        let alg_editor = alg_editor.clone();
                        let drag_id = item.alg_id.clone();
                        let drop_id = item.alg_id.clone();
                        let dragging = !dragged_alg.is_empty()
                            && dragged_alg.as_str() == item.alg_id.as_str();
                        let drag_over = !drag_over_alg.is_empty()
                            && drag_over_alg.as_str() == item.alg_id.as_str();
                        html! {
                            <div
                                data-alg-id={drop_id.clone()}
                                class={classes!(
                                    "algItem",
                                    "borderedContainer",
                                    item.hidden.then_some("algHidden"),
                                    dragging.then_some("algDragging"),
                                    drag_over.then_some("algDragOver")
                                )}
                                ondragenter={(!item.hidden).then(|| Callback::from({
                                    let drag_over_alg_enter = drag_over_alg_enter.clone();
                                    let drop_id = drop_id.clone();
                                    move |event: DragEvent| {
                                        event.prevent_default();
                                        drag_over_alg_enter.set(drop_id.clone());
                                    }
                                }))}
                                ondragover={(!item.hidden).then(|| Callback::from({
                                    let drag_over_alg_over = drag_over_alg_over.clone();
                                    let drop_id = drop_id.clone();
                                    move |event: DragEvent| {
                                        event.prevent_default();
                                        drag_over_alg_over.set(drop_id.clone());
                                    }
                                }))}
                                ondragleave={(!item.hidden).then(|| Callback::from({
                                    let drag_over_alg_leave = drag_over_alg_leave.clone();
                                    let drop_id = drop_id.clone();
                                    move |_| {
                                        if drag_over_alg_leave.as_str() == drop_id.as_str() {
                                            drag_over_alg_leave.set(String::new());
                                        }
                                    }
                                }))}
                                ondrop={(!item.hidden).then(|| Callback::from(move |event: DragEvent| {
                                    event.prevent_default();
                                    let from = event
                                        .data_transfer()
                                        .and_then(|transfer| transfer.get_data("text/plain").ok())
                                        .filter(|id| !id.is_empty())
                                        .unwrap_or_else(|| dragged_alg_drop.to_string());
                                    if !from.is_empty() && from != drop_id.as_str() {
                                        on_reorder_drop.emit((from, drop_id.clone()));
                                    }
                                    dragged_alg_drop.set(String::new());
                                    drag_over_alg_drop.set(String::new());
                                }))}
                            >
                                if !item.hidden {
                                    <button
                                        type="button"
                                        class={classes!(
                                            "algHandle",
                                            firefox_android_touch_drag.then_some("algTouchDrag")
                                        )}
                                        draggable="true"
                                        title="Drag to reorder"
                                        aria-label="Drag to reorder"
                                        onpointerdown={Callback::from({
                                            let dragged_alg_pointer_down = dragged_alg_pointer_down.clone();
                                            let drag_id = drag_id.clone();
                                            move |event: PointerEvent| {
                                                if !firefox_android_touch_drag {
                                                    return;
                                                }
                                                if event.pointer_type() != "touch"
                                                    && event.pointer_type() != "pen"
                                                {
                                                    return;
                                                }
                                                event.prevent_default();
                                                let handle = event
                                                    .target_unchecked_into::<Element>();
                                                let _ = handle.set_pointer_capture(event.pointer_id());
                                                dragged_alg_pointer_down.set(drag_id.clone());
                                            }
                                        })}
                                        onpointermove={Callback::from({
                                            let dragged_alg_pointer_move = dragged_alg_pointer_move.clone();
                                            let drag_over_alg_pointer_move = drag_over_alg_pointer_move.clone();
                                            move |event: PointerEvent| {
                                                if !firefox_android_touch_drag {
                                                    return;
                                                }
                                                if dragged_alg_pointer_move.is_empty()
                                                    || (event.pointer_type() != "touch"
                                                        && event.pointer_type() != "pen")
                                                {
                                                    return;
                                                }
                                                event.prevent_default();
                                                let Some(document) = web_sys::window()
                                                    .and_then(|window| window.document())
                                                else {
                                                    return;
                                                };
                                                let target = document
                                                    .element_from_point(
                                                        event.client_x() as f32,
                                                        event.client_y() as f32,
                                                    )
                                                    .and_then(|element| {
                                                        element
                                                            .closest(".algItem:not(.algHidden)")
                                                            .ok()
                                                            .flatten()
                                                    });
                                                let target_id = target
                                                    .and_then(|element| {
                                                        element.get_attribute("data-alg-id")
                                                    })
                                                    .unwrap_or_default();
                                                drag_over_alg_pointer_move.set(target_id);
                                            }
                                        })}
                                        onpointerup={Callback::from({
                                            let dragged_alg_pointer_up = dragged_alg_pointer_up.clone();
                                            let drag_over_alg_pointer_up = drag_over_alg_pointer_up.clone();
                                            let on_reorder_pointer = on_reorder_pointer.clone();
                                            move |event: PointerEvent| {
                                                if !firefox_android_touch_drag {
                                                    return;
                                                }
                                                if event.pointer_type() != "touch"
                                                    && event.pointer_type() != "pen"
                                                {
                                                    return;
                                                }
                                                event.prevent_default();
                                                let from = dragged_alg_pointer_up.to_string();
                                                let to = web_sys::window()
                                                    .and_then(|window| window.document())
                                                    .and_then(|document| {
                                                        document.element_from_point(
                                                            event.client_x() as f32,
                                                            event.client_y() as f32,
                                                        )
                                                    })
                                                    .and_then(|element| {
                                                        element
                                                            .closest(".algItem:not(.algHidden)")
                                                            .ok()
                                                            .flatten()
                                                    })
                                                    .and_then(|element| {
                                                        element.get_attribute("data-alg-id")
                                                    })
                                                    .unwrap_or_else(|| {
                                                        drag_over_alg_pointer_up.to_string()
                                                    });
                                                if !from.is_empty() && !to.is_empty() && from != to {
                                                    on_reorder_pointer.emit((from, to));
                                                }
                                                dragged_alg_pointer_up.set(String::new());
                                                drag_over_alg_pointer_up.set(String::new());
                                            }
                                        })}
                                        onpointercancel={Callback::from({
                                            let dragged_alg_pointer_cancel = dragged_alg_pointer_cancel.clone();
                                            let drag_over_alg_pointer_cancel = drag_over_alg_pointer_cancel.clone();
                                            move |_| {
                                                dragged_alg_pointer_cancel.set(String::new());
                                                drag_over_alg_pointer_cancel.set(String::new());
                                            }
                                        })}
                                        ondragstart={Callback::from({
                                            let dragged_alg_start = dragged_alg_start.clone();
                                            let drag_id = drag_id.clone();
                                            move |event: DragEvent| {
                                                if let Some(transfer) = event.data_transfer() {
                                                    let _ = transfer.set_data("text/plain", &drag_id);
                                                    transfer.set_drop_effect("move");
                                                }
                                                dragged_alg_start.set(drag_id.clone());
                                            }
                                        })}
                                        ondragend={Callback::from({
                                            let dragged_alg_end = dragged_alg_end.clone();
                                            let drag_over_alg_leave = drag_over_alg_leave.clone();
                                            move |_| {
                                                dragged_alg_end.set(String::new());
                                                drag_over_alg_leave.set(String::new());
                                            }
                                        })}
                                    >
                                        <MaterialIcon name="drag_indicator" />
                                    </button>
                                }
                                if item.hidden {
                                    <span class="algText">{&item.alg}</span>
                                    <button
                                        class="algAction"
                                        title="Unhide algorithm"
                                        onclick={Callback::from(move |_| on_hide_alg.emit(item.clone()))}
                                    >
                                        <MaterialIcon name="visibility" />
                                    </button>
                                } else if editing {
                                    <AlgEditorRow
                                        value={alg_editor.as_ref().map(|(_, value)| value.clone()).unwrap_or_default()}
                                        save_title="Save algorithm"
                                        cancel_title="Cancel edit"
                                        on_input={{
                                            let alg_editor = alg_editor.clone();
                                            Callback::from(move |value: String| {
                                                if let Some((id, _)) = alg_editor.as_ref() {
                                                    alg_editor.set(Some((id.clone(), value)));
                                                }
                                            })
                                        }}
                                        on_save={save_editor.clone()}
                                        on_cancel={cancel_editor.clone()}
                                    />
                                } else {
                                    <span class="algText">{&item.alg}</span>
                                    if item.user {
                                        <button
                                            class="algAction"
                                            title="Edit algorithm"
                                            onclick={{
                                                let alg_editor = alg_editor.clone();
                                                let id = item.alg_id.clone();
                                                let value = item.alg.clone();
                                                Callback::from(move |_| alg_editor.set(Some((Some(id.clone()), value.clone()))))
                                            }}
                                        >
                                            <MaterialIcon name="edit" />
                                        </button>
                                        <button
                                            class="algAction"
                                            title="Delete algorithm"
                                            onclick={{
                                                let id = item.alg_id.clone();
                                                Callback::from(move |_| on_delete_alg.emit(id.clone()))
                                            }}
                                        >
                                            <MaterialIcon name="close" />
                                        </button>
                                        <button
                                            class="algAction"
                                            title="Hide algorithm"
                                            onclick={Callback::from(move |_| on_hide_alg.emit(item.clone()))}
                                        >
                                            <MaterialIcon name="visibility_off" />
                                        </button>
                                    } else {
                                        <button
                                            class="algAction"
                                            title="Hide algorithm"
                                            onclick={Callback::from(move |_| on_hide_alg.emit(item.clone()))}
                                        >
                                            <MaterialIcon name="visibility_off" />
                                        </button>
                                    }
                                }
                            </div>
                        }
                    })}
                    if let Some((None, value)) = alg_editor.as_ref() {
                        <div class="algItem algNewItem borderedContainer">
                            <AlgEditorRow
                                value={value.clone()}
                                placeholder="Enter a new algorithm"
                                save_title="Add algorithm"
                                cancel_title="Cancel"
                                on_input={{
                                    let alg_editor = alg_editor.clone();
                                    Callback::from(move |value: String| alg_editor.set(Some((None, value))))
                                }}
                                on_save={save_editor}
                                on_cancel={cancel_editor}
                            />
                        </div>
                    } else {
                        <div class="rowFlex algAddRow">
                            <button
                                class="abutton iconButton algAddButton"
                                title="Add algorithm"
                                onclick={{
                                    let alg_editor = alg_editor.clone();
                                    Callback::from(move |_| alg_editor.set(Some((None, String::new()))))
                                }}
                            >
                                <MaterialIcon name="add" />
                            </button>
                            <button
                                class="abutton iconButton algVisibilityButton"
                                title={if *show_hidden { "Hide hidden algorithms" } else { "Show hidden algorithms" }}
                                onclick={{
                                    let show_hidden = show_hidden.clone();
                                    Callback::from(move |_| show_hidden.set(!*show_hidden))
                                }}
                            >
                                <MaterialIcon name={if *show_hidden { "visibility_off" } else { "visibility" }} />
                            </button>
                        </div>
                    }
                </div>
            }
        </ModalDialog>
    }
}
