use actix_web::{web, App, HttpServer, HttpResponse};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus { Pending, InProgress, Completed, Cancelled }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority { Critical, High, Medium, Low }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TaskCategory {
    BloodCollection, CrossMatching, Transfusion, ComponentPreparation,
    QualityControl, Inventory, EmergencySupply, Testing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Staff {
    pub id: String,
    pub name: String,
    pub role: String,
    pub specialization: String,
    pub active_tasks: usize,
    pub avatar_initials: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: TaskCategory,
    pub priority: TaskPriority,
    pub status: TaskStatus,
    pub assigned_to: Option<String>,
    pub assigned_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub blood_type: Option<String>,
    pub units: Option<u32>,
    pub patient_id: Option<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: String,
    pub category: TaskCategory,
    pub priority: TaskPriority,
    pub blood_type: Option<String>,
    pub units: Option<u32>,
    pub patient_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignTaskRequest { pub staff_id: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: TaskStatus,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStats {
    pub total_tasks: usize,
    pub pending: usize,
    pub in_progress: usize,
    pub completed_today: usize,
    pub critical_tasks: usize,
    pub total_staff: usize,
}

pub struct AppState {
    pub tasks: RwLock<HashMap<String, Task>>,
    pub staff: RwLock<HashMap<String, Staff>>,
}

impl AppState {
    pub fn new() -> Self {
        let mut staff_map = HashMap::new();
        let staff_data = vec![
            ("Dr. Sarah Okonkwo", "Hematologist", "Transfusion Medicine", "SO"),
            ("Marcus Chen", "Lab Technician", "Blood Typing & Crossmatch", "MC"),
            ("Priya Nair", "Senior Tech", "Component Preparation", "PN"),
            ("James Oduya", "Phlebotomist", "Blood Collection", "JO"),
            ("Elena Vasquez", "Lab Technician", "Quality Control", "EV"),
            ("Dr. Tom Ricci", "Transfusion Specialist", "Emergency Protocols", "TR"),
        ];
        for (name, role, spec, initials) in staff_data {
            let id = Uuid::new_v4().to_string();
            staff_map.insert(id.clone(), Staff {
                id, name: name.into(), role: role.into(),
                specialization: spec.into(), active_tasks: 0,
                avatar_initials: initials.into(),
            });
        }

        let mut tasks_map = HashMap::new();
        let staff_ids: Vec<String> = staff_map.keys().cloned().collect();

        let sample: Vec<(&str,&str,TaskCategory,TaskPriority,TaskStatus,Option<&str>,Option<u32>,Option<&str>)> = vec![
            ("Emergency O-Neg Supply — ICU","Prepare 4 units O-negative for ICU patient",TaskCategory::EmergencySupply,TaskPriority::Critical,TaskStatus::InProgress,Some("O-"),Some(4),Some("PAT-001")),
            ("Cross-match for Scheduled Surgery","Cross-match 2 units A+ for OR patient",TaskCategory::CrossMatching,TaskPriority::High,TaskStatus::Pending,Some("A+"),Some(2),Some("PAT-002")),
            ("Daily Inventory Audit","Count and log current blood product inventory",TaskCategory::Inventory,TaskPriority::Medium,TaskStatus::Pending,None,None,None),
            ("FFP Thawing — Trauma Bay","Thaw 2 units FFP for trauma bay standby",TaskCategory::ComponentPreparation,TaskPriority::High,TaskStatus::InProgress,None,Some(2),Some("PAT-003")),
            ("Donor Collection — Walk-in","Collect whole blood from scheduled donors",TaskCategory::BloodCollection,TaskPriority::Low,TaskStatus::Pending,None,None,None),
            ("QC — Platelet Agitator Check","Verify platelet storage equipment is within spec",TaskCategory::QualityControl,TaskPriority::Medium,TaskStatus::Completed,None,None,None),
            ("HIV & Hep B Serology Testing","Run serology panel on incoming donations",TaskCategory::Testing,TaskPriority::High,TaskStatus::InProgress,None,None,None),
            ("Transfusion — Ward 3B","Administer 1 unit packed red cells to patient",TaskCategory::Transfusion,TaskPriority::High,TaskStatus::Pending,Some("B+"),Some(1),Some("PAT-004")),
        ];

        for (i, (title, desc, cat, pri, status, bt, units, pid)) in sample.into_iter().enumerate() {
            let id = Uuid::new_v4().to_string();
            let assigned_id = if i % 3 != 2 { Some(staff_ids[i % staff_ids.len()].clone()) } else { None };
            let assigned_name = assigned_id.as_ref().and_then(|sid| staff_map.get(sid)).map(|s| s.name.clone());
            if let Some(ref sid) = assigned_id {
                if let Some(s) = staff_map.get_mut(sid) {
                    if status != TaskStatus::Completed { s.active_tasks += 1; }
                }
            }
            tasks_map.insert(id.clone(), Task {
                id, title: title.into(), description: desc.into(),
                category: cat, priority: pri, status,
                assigned_to: assigned_id, assigned_name,
                created_at: Utc::now(), blood_type: bt.map(|s| s.into()),
                units, patient_id: pid.map(|s| s.into()), notes: String::new(),
            });
        }
        AppState { tasks: RwLock::new(tasks_map), staff: RwLock::new(staff_map) }
    }
}

async fn get_tasks(state: web::Data<Arc<AppState>>) -> HttpResponse {
    let tasks = state.tasks.read();
    let mut list: Vec<&Task> = tasks.values().collect();
    list.sort_by(|a, b| {
        let p = |x: &TaskPriority| match x { TaskPriority::Critical=>0, TaskPriority::High=>1, TaskPriority::Medium=>2, TaskPriority::Low=>3 };
        p(&a.priority).cmp(&p(&b.priority)).then(b.created_at.cmp(&a.created_at))
    });
    HttpResponse::Ok().json(list)
}

async fn get_staff(state: web::Data<Arc<AppState>>) -> HttpResponse {
    let staff = state.staff.read();
    let list: Vec<&Staff> = staff.values().collect();
    HttpResponse::Ok().json(list)
}

async fn create_task(state: web::Data<Arc<AppState>>, body: web::Json<CreateTaskRequest>) -> HttpResponse {
    let id = Uuid::new_v4().to_string();
    let task = Task {
        id: id.clone(), title: body.title.clone(), description: body.description.clone(),
        category: body.category.clone(), priority: body.priority.clone(),
        status: TaskStatus::Pending, assigned_to: None, assigned_name: None,
        created_at: Utc::now(), blood_type: body.blood_type.clone(),
        units: body.units, patient_id: body.patient_id.clone(), notes: String::new(),
    };
    state.tasks.write().insert(id, task.clone());
    HttpResponse::Created().json(task)
}

async fn assign_task(state: web::Data<Arc<AppState>>, path: web::Path<String>, body: web::Json<AssignTaskRequest>) -> HttpResponse {
    let task_id = path.into_inner();
    let mut tasks = state.tasks.write();
    let mut staff = state.staff.write();
    let task = match tasks.get_mut(&task_id) {
        Some(t) => t,
        None => return HttpResponse::NotFound().json(serde_json::json!({"error":"not found"})),
    };
    if let Some(old) = task.assigned_to.clone() {
        if let Some(s) = staff.get_mut(&old) { if s.active_tasks > 0 { s.active_tasks -= 1; } }
    }
    let sm = match staff.get_mut(&body.staff_id) {
        Some(s) => s,
        None => return HttpResponse::NotFound().json(serde_json::json!({"error":"staff not found"})),
    };
    sm.active_tasks += 1;
    task.assigned_to = Some(body.staff_id.clone());
    task.assigned_name = Some(sm.name.clone());
    if task.status == TaskStatus::Pending { task.status = TaskStatus::InProgress; }
    HttpResponse::Ok().json(task.clone())
}

async fn update_task_status(state: web::Data<Arc<AppState>>, path: web::Path<String>, body: web::Json<UpdateStatusRequest>) -> HttpResponse {
    let task_id = path.into_inner();
    let mut tasks = state.tasks.write();
    let mut staff = state.staff.write();
    let task = match tasks.get_mut(&task_id) {
        Some(t) => t,
        None => return HttpResponse::NotFound().json(serde_json::json!({"error":"not found"})),
    };
    let completing = matches!(body.status, TaskStatus::Completed | TaskStatus::Cancelled)
        && !matches!(task.status, TaskStatus::Completed | TaskStatus::Cancelled);
    if completing {
        if let Some(sid) = task.assigned_to.clone() {
            if let Some(s) = staff.get_mut(&sid) { if s.active_tasks > 0 { s.active_tasks -= 1; } }
        }
    }
    task.status = body.status.clone();
    if let Some(n) = &body.notes { if !n.is_empty() { task.notes = n.clone(); } }
    HttpResponse::Ok().json(task.clone())
}

async fn get_stats(state: web::Data<Arc<AppState>>) -> HttpResponse {
    let tasks = state.tasks.read();
    let staff = state.staff.read();
    let today = Utc::now().date_naive();
    HttpResponse::Ok().json(AppStats {
        total_tasks: tasks.len(),
        pending: tasks.values().filter(|t| t.status == TaskStatus::Pending).count(),
        in_progress: tasks.values().filter(|t| t.status == TaskStatus::InProgress).count(),
        completed_today: tasks.values().filter(|t| t.status == TaskStatus::Completed && t.created_at.date_naive() == today).count(),
        critical_tasks: tasks.values().filter(|t| t.priority == TaskPriority::Critical && t.status != TaskStatus::Completed).count(),
        total_staff: staff.len(),
    })
}

async fn index() -> HttpResponse {
    HttpResponse::Ok().content_type("text/html; charset=utf-8").body(HTML)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = Arc::new(AppState::new());
    println!("🩸 Blood Bank Task Manager → http://127.0.0.1:8080");
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .app_data(web::JsonConfig::default().error_handler(|err, _| {
                let msg = format!("{}", err);
                actix_web::error::InternalError::from_response(err,
                    HttpResponse::BadRequest().json(serde_json::json!({"error": msg}))).into()
            }))
            .route("/", web::get().to(index))
            .route("/api/tasks", web::get().to(get_tasks))
            .route("/api/tasks", web::post().to(create_task))
            .route("/api/tasks/{id}/assign", web::put().to(assign_task))
            .route("/api/tasks/{id}/status", web::put().to(update_task_status))
            .route("/api/staff", web::get().to(get_staff))
            .route("/api/stats", web::get().to(get_stats))
    })
    .bind("127.0.0.1:8080")?.run().await
}

const HTML: &str = include_str!("index.html");
