use actix_web::{web, HttpResponse};
use chrono::Utc;

use crate::{models::Course, state::AppState};
use super::models::Course;
use chrono::Utc;
// GET /health

pub async fn health_check_handler(app_state: web::Data<AppState>) -> HttpResponse {
    let mut visit_count = app_state.visit_count.lock().unwrap();
    *visit_count += 1;

    HttpResponse::Ok().json(format!(
        "{}. Visited {} times.",
        app_state.health_check_response, *visit_count
    ))
}

// POST /courses/
pub async fn new_course(
    new_course: web::Json<Course>,
    app_state: web::Data<AppState>,
) -> HttpResponse {
    let course_count_for_user = app_state
        .courses
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.tutor_id == new_course.tutor_id)
        .count();

    let new_course = Course {
        tutor_id: new_course.tutor_id,
        course_id: Some((course_count_for_user + 1) as i32),
        course_name: new_course.course_name.clone(),
        posted_time: Some(Utc::now().naive_utc()),
    };

    app_state.courses.lock().unwrap().push(new_course);
    HttpResponse::Ok().json("Added course")
}

// GET /courses/{tutor_id}
pub async fn get_courses_for_tutor(
    path: web::Path<i32>,
    app_state: web::Data<AppState>,
) -> HttpResponse {
    let tutor_id = path.into_inner();
    let courses = app_state.courses.lock().unwrap();

    let filtered: Vec<Course> = courses
        .iter()
        .cloned()
        .filter(|c| c.tutor_id == tutor_id)
        .collect();

    HttpResponse::Ok().json(filtered)
}

// GET /courses/{tutor_id}/{course_id}
pub async fn get_course_detail(
    path: web::Path<(i32, i32)>,
    app_state: web::Data<AppState>,
) -> HttpResponse {
    let (tutor_id, course_id) = path.into_inner();
    let courses = app_state.courses.lock().unwrap();

    if let Some(course) = courses
        .iter()
        .find(|c| c.tutor_id == tutor_id && c.course_id == Some(course_id))
    {
        HttpResponse::Ok().json(course)
    } else {
        HttpResponse::NotFound().json("Course not found")
    }
}

#[cfg(test)]
 mod tests {                                                            

    use super::*;                                                      

    use actix_web::http::StatusCode; 
    use std::sync::Mutex; 
  
    #[actix_rt::test]                                                  

    async fn post_course_test() { 
        let course  = web::Json(Course {                               

            tutor_id: 1, 
            course_name: "Hello, this is test course".into(), 
            course_id: None, 
            posted_time: None, 
        }); 
        let app_state: web::Data<AppState> = web::Data::new(AppState { 

            health_check_response: "".to_string(), 
            visit_count: Mutex::new(0), 
            courses: Mutex::new(vec![]), 
        }); 
        let resp = new_course(course, app_state).await;                

        assert_eq!(resp.status(), StatusCode::OK);                     

    } 
}