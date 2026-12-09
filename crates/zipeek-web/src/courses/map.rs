use std::collections::BTreeMap;
use gloo::events::{EventListener, EventListenerOptions};
use wasm_bindgen::JsCast;
use web_sys::{Element, WheelEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::{WorldFeature, WorldFeatureId};

const ART: &str = include_str!("../../static/courses/world.svg");
const WIDTH: f64 = 1536.0;
const HEIGHT: f64 = 1024.0;

#[derive(Clone, Copy)]
struct Camera { zoom: f64, x: f64, y: f64 }
impl Default for Camera { fn default() -> Self { Self { zoom: 1.0, x: 0.0, y: 0.0 } } }
impl Camera {
    fn constrain(&mut self) {
        self.x = self.x.clamp(0.0, WIDTH - WIDTH/self.zoom);
        self.y = self.y.clamp(0.0, HEIGHT - HEIGHT/self.zoom);
    }
    fn paint(self, host: &NodeRef) {
        if let Some(svg) = host.cast::<Element>().and_then(|e| e.first_element_child()) {
            let _ = svg.set_attribute("viewBox", &format!("{} {} {} {}", self.x,self.y,WIDTH/self.zoom,HEIGHT/self.zoom));
        }
    }
    fn zoom(&mut self, factor:f64, anchor:(f64,f64)) {
        let before=self.zoom;
        self.zoom=(self.zoom*factor).clamp(1.0,8.0);
        self.x += anchor.0*WIDTH*(1.0/before-1.0/self.zoom);
        self.y += anchor.1*HEIGHT*(1.0/before-1.0/self.zoom);
        self.constrain();
    }
}
fn hit(event:&PointerEvent)->Option<WorldFeatureId> {
    let element=event.target()?.dyn_into::<Element>().ok()?;
    element.closest("[data-world-feature][data-enabled='true']").ok()??.get_attribute("data-world-feature")?.parse().ok()
}
fn dimensions(host:&NodeRef)->Option<(f64,f64,f64,f64)> {
    let rect=host.cast::<Element>()?.get_bounding_client_rect();
    let scale=(rect.width()/WIDTH).min(rect.height()/HEIGHT);
    if scale<=0.0 { return None; }
    let w=WIDTH*scale; let h=HEIGHT*scale;
    Some((rect.left()+(rect.width()-w)/2.0,rect.top()+(rect.height()-h)/2.0,w,h))
}
#[derive(Properties, PartialEq)]
pub struct WorldMapProps {
    pub features: Vec<WorldFeature>,
    pub owned: std::collections::BTreeSet<WorldFeatureId>,
    pub selected: Option<WorldFeatureId>,
    pub on_select: Callback<Option<WorldFeatureId>>,
}
#[function_component(WorldMap)]
pub fn world_map(props:&WorldMapProps)->Html {
    let host=use_node_ref();
    let camera=use_mut_ref(Camera::default);
    let pointers=use_mut_ref(BTreeMap::<i32,(f64,f64)>::new);
    let pressed=use_mut_ref(|| None::<WorldFeatureId>);
    let moved=use_mut_ref(|| false);
    let active=use_state_eq(|| 0_usize);
    let enabled=props.features.iter().filter(|f|f.set_count>0).cloned().collect::<Vec<_>>();
    {
        let host=host.clone();
        use_effect_with((),move |_| {
            if let Some(element)=host.cast::<Element>() { element.set_inner_html(ART); }
            move || { if let Some(element)=host.cast::<Element>() { element.set_inner_html(""); } }
        });
    }
    {
        let host=host.clone();
        use_effect_with((props.features.clone(),props.selected.clone(),*active,props.owned.clone()),move |(features,selected,index,owned)| {
            if let Some(element)=host.cast::<Element>() {
                let mut i=0;
                for f in features {
                    if let Ok(Some(path))=element.query_selector(&format!("#{}",f.id)) {
                        let enabled=f.set_count>0;
                        let _=path.set_attribute("data-enabled",if enabled {"true"} else {"false"});
                        let _=path.set_attribute("aria-label",&f.title);
                        let _=path.set_attribute("role",if enabled {"option"} else {"presentation"});
                        let _=path.set_attribute("data-owned",if owned.contains(&f.id) {"true"} else {"false"});
                        let _=path.set_attribute("aria-selected",if selected.as_ref()==Some(&f.id) {"true"} else {"false"});
                        let _=path.set_attribute("data-keyboard-active",if enabled && i==*index {"true"} else {"false"});
                    }
                    if f.set_count>0 { i+=1; }
                }
            }
            || ()
        });
    }
    {
        let host=host.clone(); let camera=camera.clone();
        use_effect_with((),move |_| {
            let listener=host.cast::<Element>().map(|el| EventListener::new_with_options(&el,"wheel",EventListenerOptions::enable_prevent_default(),move |e| {
                let Some(e)=e.dyn_ref::<WheelEvent>() else {return};
                e.prevent_default();
                if let Some((x,y,w,h))=dimensions(&host) {
                    let delta=e.delta_y()*match e.delta_mode(){1=>16.0,2=>h,_=>1.0};
                    let mut c=camera.borrow_mut();
                    c.zoom((-delta*0.0015).exp(),(((f64::from(e.client_x())-x)/w).clamp(0.0,1.0),((f64::from(e.client_y())-y)/h).clamp(0.0,1.0)));c.paint(&host);
                }
            }));
            move || drop(listener)
        });
    }
    let down={let pointers=pointers.clone();let pressed=pressed.clone();let moved=moved.clone();let host=host.clone(); Callback::from(move |e:PointerEvent| {
        if e.button()!=0 {return;}
        let mut points=pointers.borrow_mut();
        if points.is_empty(){*pressed.borrow_mut()=hit(&e);*moved.borrow_mut()=false;}else{*moved.borrow_mut()=true;}
        points.insert(e.pointer_id(),(f64::from(e.client_x()),f64::from(e.client_y())));
        if let Some(el)=host.cast::<Element>() {let _=el.set_pointer_capture(e.pointer_id());}
    })};
    let motion={let pointers=pointers.clone();let moved=moved.clone();let host=host.clone();let camera=camera.clone();Callback::from(move |e:PointerEvent| {
        let mut points=pointers.borrow_mut();let Some(old)=points.get(&e.pointer_id()).copied() else{return};
        let new=(f64::from(e.client_x()),f64::from(e.client_y()));
        let Some((x,y,w,h))=dimensions(&host) else{return};
        let dx=new.0-old.0;let dy=new.1-old.1;
        if dx.abs()+dy.abs()>1.0 {*moved.borrow_mut()=true;}
        let mut c=camera.borrow_mut();
        if let Some((_,other))=points.iter().find(|(id,_)|**id!=e.pointer_id()) {
            let before=(old.0-other.0).hypot(old.1-other.1);let after=(new.0-other.0).hypot(new.1-other.1);
            if before>1.0 {c.zoom(after/before,(((new.0+other.0)/2.0-x)/w,((new.1+other.1)/2.0-y)/h));}
        } else {let z=c.zoom;c.x-=dx*WIDTH/(w*z);c.y-=dy*HEIGHT/(h*z);c.constrain();}
        points.insert(e.pointer_id(),new);c.paint(&host);
    })};
    let up={let pointers=pointers.clone();let moved=moved.clone();let pressed=pressed.clone();let host=host.clone();let select=props.on_select.clone(); Callback::from(move |e:PointerEvent| {
        if pointers.borrow_mut().remove(&e.pointer_id()).is_none(){return;}
        if let Some(el)=host.cast::<Element>(){let _=el.release_pointer_capture(e.pointer_id());}
        if pointers.borrow().is_empty(){let target=pressed.borrow_mut().take();if !*moved.borrow() && target.is_some(){select.emit(target);}}
    })};
    let cancel={let pointers=pointers.clone();let pressed=pressed.clone();let moved=moved.clone();Callback::from(move |e:PointerEvent|{pointers.borrow_mut().remove(&e.pointer_id());*pressed.borrow_mut()=None;*moved.borrow_mut()=true;})};
    let keyboard={let active=active.clone();let select=props.on_select.clone();let enabled=enabled.clone();Callback::from(move |e:KeyboardEvent| {
        if enabled.is_empty(){return;}
        let i=(*active).min(enabled.len()-1);
        match e.key().as_str(){"ArrowRight"|"ArrowDown"=>active.set((i+1)%enabled.len()),"ArrowLeft"|"ArrowUp"=>active.set((i+enabled.len()-1)%enabled.len()),"Home"=>active.set(0),"End"=>active.set(enabled.len()-1),"Enter"|" "=>select.emit(Some(enabled[i].id.clone())),"Escape"=>select.emit(None),_=>return}e.prevent_default();
    })};
    let zoom_button=|factor:f64|{let camera=camera.clone();let host=host.clone();Callback::from(move |_:MouseEvent|{let mut c=camera.borrow_mut();if factor==0.0{*c=Camera::default();}else{c.zoom(factor,(0.5,0.5));}c.paint(&host);})};
    let active_id=enabled.get(*active).map(|f|f.id.to_string());
    html!{<><div ref={host} class="courses-map absolute inset-0" role="listbox" tabindex="0" aria-label="World locations" aria-activedescendant={active_id} onkeydown={keyboard} onpointerdown={down} onpointermove={motion} onpointerup={up} onpointercancel={cancel.clone()} onlostpointercapture={cancel}/>
    <div class="absolute bottom-3 left-3 flex gap-1 rounded-lg border border-line bg-surface p-1">
    {for [(IconData::LUCIDE_PLUS,"Zoom in",1.25),(IconData::LUCIDE_MINUS,"Zoom out",0.8),(IconData::LUCIDE_MAXIMIZE,"Fit map",0.0)].into_iter().map(|(icon,label,factor)|html!{<button type="button" aria-label={label} title={label} class="grid size-9 place-items-center rounded-md hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" onclick={zoom_button(factor)}><Icon data={icon} width="18px"/></button>})}</div></>}
}
