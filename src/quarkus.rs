//! What quarkus-smallrye-openapi adds on top of SmallRye: operation summaries, security requirements with
//! 401/403 responses, 400 responses for bodies, the configured security scheme and the default info.

use std::collections::HashMap;

use crate::index::{Anno, ClassId, Index, MethodId, Target};
use crate::model::{self, M, MK, V};
use crate::scan::jaxrs::{METHOD_REF_EXT, MethodRefs};
use crate::scan::params::is_http_method;

pub struct SecurityScheme {
    pub name: String,
    pub description: String,
    pub scheme_type: String,
    pub scheme: String,
    pub bearer_format: Option<String>,
}

const AUTHENTICATED: &str = "io.quarkus.security.Authenticated";
const PERMISSIONS_ALLOWED: &str = "io.quarkus.security.PermissionsAllowed";
const ROLES_ALLOWED: &str = "jakarta.annotation.security.RolesAllowed";
const AUTHORIZATION_POLICY: &str = "io.quarkus.vertx.http.security.AuthorizationPolicy";
const IF_BUILD_PROFILE: &str = "io.quarkus.arc.profile.IfBuildProfile";
const UNLESS_BUILD_PROFILE: &str = "io.quarkus.arc.profile.UnlessBuildProfile";
const IF_BUILD_PROPERTY: &str = "io.quarkus.arc.properties.IfBuildProperty";
const UNLESS_BUILD_PROPERTY: &str = "io.quarkus.arc.properties.UnlessBuildProperty";
const SECURITY_REQUIREMENT: &str =
    "org.eclipse.microprofile.openapi.annotations.security.SecurityRequirement";

fn find_http_method(idx: &Index, m: MethodId) -> Option<MethodId> {
    if idx
        .method(m)
        .annotations
        .iter()
        .any(|a| is_http_method(&a.name))
    {
        return Some(m);
    }
    let mi = idx.method(m);
    let mut current = idx.classes[m.class]
        .super_type
        .as_ref()
        .and_then(|s| idx.id(&s.name()));
    while let Some(c) = current {
        for (i, other) in idx.classes[c].methods.iter().enumerate() {
            if other.name == mi.name
                && other.params.len() == mi.params.len()
                && other.annotations.iter().any(|a| is_http_method(&a.name))
            {
                return Some(MethodId { class: c, idx: i });
            }
        }
        current = idx.classes[c]
            .super_type
            .as_ref()
            .and_then(|s| idx.id(&s.name()));
    }
    for it in idx.interfaces(m.class) {
        if let Some(ic) = idx.id(&it.name()) {
            for (i, other) in idx.classes[ic].methods.iter().enumerate() {
                if other.name == mi.name
                    && other.params.len() == mi.params.len()
                    && other.annotations.iter().any(|a| is_http_method(&a.name))
                {
                    return Some(MethodId { class: ic, idx: i });
                }
            }
        }
    }
    None
}

fn has_security_requirement(idx: &Index, m: MethodId) -> bool {
    idx.method(m)
        .annotations
        .iter()
        .any(|a| a.name == SECURITY_REQUIREMENT)
        || idx.classes[m.class]
            .annotations
            .iter()
            .any(|a| a.name == SECURITY_REQUIREMENT)
}

/// Method references (resource class, method) with a security annotation and its values, as Quarkus' `getMethods`.
fn secured_methods(idx: &Index, annotation: &str) -> HashMap<(ClassId, MethodId), Vec<String>> {
    let mut out = HashMap::new();
    for (target, anno) in idx.annotations(annotation) {
        let values = anno.string_array("value").unwrap_or_default();
        match target {
            Target::Method(m) => {
                if let Some(http) = find_http_method(idx, m)
                    && !has_security_requirement(idx, m)
                {
                    out.entry((m.class, http)).or_insert(values);
                }
            }
            Target::Class(c) => {
                for m in class_methods(idx, c) {
                    if idx
                        .method(m)
                        .annotations
                        .iter()
                        .any(|a| a.name == annotation)
                    {
                        continue;
                    }
                    if find_http_method(idx, m).is_some() && !has_security_requirement(idx, m) {
                        let resource = if idx.classes[m.class].flags.interface {
                            m.class
                        } else {
                            c
                        };
                        out.entry((resource, m)).or_insert_with(|| values.clone());
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Quarkus' `getMethods(ClassInfo)`: own methods, methods of direct interfaces, and of superclasses.
fn class_methods(idx: &Index, c: ClassId) -> Vec<MethodId> {
    let ci = &idx.classes[c];
    let mut out: Vec<MethodId> = (0..ci.methods.len())
        .map(|i| MethodId { class: c, idx: i })
        .collect();
    for it in &ci.interfaces {
        if let Some(ic) = idx.id(&it.name()) {
            out.extend((0..idx.classes[ic].methods.len()).map(|i| MethodId { class: ic, idx: i }));
        }
    }
    if let Some(sc) = ci.super_type.as_ref().and_then(|s| idx.id(&s.name())) {
        out.extend(class_methods(idx, sc));
    }
    out
}

/// Whether Quarkus' class-name map contains the reference created for (resource class, method).
fn in_class_name_map(idx: &Index, class: ClassId, m: MethodId) -> bool {
    if !idx
        .method(m)
        .annotations
        .iter()
        .any(|a| is_http_method(&a.name))
    {
        return false;
    }
    if m.class == class {
        return !idx.classes[class].flags.interface && !idx.classes[class].flags.abstract_;
    }
    let declaring = &idx.classes[m.class];
    (declaring.flags.interface || declaring.flags.abstract_)
        && idx.is_a(&idx.classes[class].name, &declaring.name)
}

fn split_camel_case(s: &str) -> String {
    // Quarkus splits with `(?<=[A-Z])(?=[A-Z][a-z])|(?<=[^A-Z])(?=[A-Z])|(?<=[A-Za-z])(?=[^A-Za-z])`;
    // the `regex` crate has no look-around, so the three cases are checked per character
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for i in 0..chars.len() {
        if i > 0 {
            let prev = chars[i - 1];
            let cur = chars[i];
            let next = chars.get(i + 1).copied();
            let a = prev.is_ascii_uppercase()
                && cur.is_ascii_uppercase()
                && next.is_some_and(|n| n.is_ascii_lowercase());
            let b = !prev.is_ascii_uppercase() && cur.is_ascii_uppercase();
            let c = prev.is_ascii_alphabetic() && !cur.is_ascii_alphabetic();
            if a || b || c {
                out.push(' ');
            }
        }
        out.push(chars[i]);
    }
    out
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn operations(openapi: &M) -> Vec<(String, M)> {
    let Some(paths) = model::get_obj(openapi, "paths") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (_, item) in model::entries(&paths) {
        for method in [
            "get", "put", "post", "delete", "options", "head", "patch", "trace",
        ] {
            if let Some(op) = model::get_obj(&item, method) {
                out.push((method.to_string(), op));
            }
        }
    }
    out
}

fn resolve_schema(openapi: &M, mut s: Option<M>) -> Option<M> {
    while let Some(cur) = s.clone() {
        if let Some(r) = model::get_ref(&cur) {
            let name = r.replace(model::SCHEMA_REF_PREFIX, "");
            s = model::get_obj(openapi, "components")
                .and_then(|c| model::get_map(&c, "schemas"))
                .and_then(|m| match m.get(&name) {
                    Some(V::Obj(o)) => Some(o.clone()),
                    _ => None,
                });
            if s.is_none() {
                break;
            }
        } else if let Some(cs) = model::get_obj(&cur, "contentSchema") {
            s = Some(cs);
            continue;
        } else {
            break;
        }
    }
    s
}

fn has_type(s: &M, t: &str) -> bool {
    model::types(s).is_some_and(|l| l.iter().any(|x| x == t))
}

fn is_file_schema(openapi: &M, s: &M) -> bool {
    if has_type(s, "string") && model::get_str(s, "format").as_deref() == Some("binary") {
        return true;
    }
    if has_type(s, "object")
        && let Some(props) = model::get_map(s, "properties")
    {
        return props.values().any(|p| match p {
            V::Obj(p) => {
                has_type(p, "string") && model::get_str(p, "format").as_deref() == Some("binary")
            }
            _ => false,
        });
    }
    if let Some(r) = model::get_ref(s) {
        let name = r.replace(model::SCHEMA_REF_PREFIX, "");
        let referenced = model::get_obj(openapi, "components")
            .and_then(|c| model::get_map(&c, "schemas"))
            .and_then(|m| match m.get(&name) {
                Some(V::Obj(o)) => Some(o.clone()),
                _ => None,
            });
        if let Some(r) = referenced {
            return is_file_schema(openapi, &r);
        }
    }
    false
}

/// `OperationFilter.filterOpenAPI`.
///
/// The roles are listed as scopes of every scheme type, which OpenAPI 3.1 allows.
pub fn operation_filter(
    idx: &Index,
    openapi: &M,
    refs: &MethodRefs,
    default_scheme: &str,
    auto_tag: bool,
) {
    let mut secured = secured_methods(idx, ROLES_ALLOWED);
    for annotation in [PERMISSIONS_ALLOWED, AUTHORIZATION_POLICY, AUTHENTICATED] {
        for method in secured_methods(idx, annotation).into_keys() {
            secured.entry(method).or_default();
        }
    }
    let scheme_name = model::get_obj(openapi, "components")
        .and_then(|c| model::get_map(&c, "securitySchemes"))
        .and_then(|m| m.keys().next().cloned())
        .unwrap_or_else(|| default_scheme.to_string());
    for (http, op) in operations(openapi) {
        let Some(V::Str(r)) = model::get(&op, METHOD_REF_EXT) else {
            continue;
        };
        let (class, m) = refs[r.parse::<usize>().unwrap()];
        let known = in_class_name_map(idx, class, m);
        if known && !model::has(&op, "summary") {
            model::set_v(
                &op,
                "summary",
                V::Str(capitalize(&split_camel_case(&idx.method(m).name))),
            );
        }
        if known && auto_tag && model::get_list(&op, "tags").is_none_or(|t| t.is_empty()) {
            let tag = split_camel_case(&idx.classes[class].simple_name);
            model::add_list(&op, "tags", V::Str(tag));
        }
        if let Some(roles) = secured.get(&(class, m)) {
            let req = model::new(MK::SecurityRequirement);
            let scopes = roles.iter().cloned().map(V::Str).collect();
            model::set_v(&req, &scheme_name, V::List(scopes));
            model::add_list(&op, "security", V::Obj(req));
            let responses = model::get_obj(&op, "responses").unwrap();
            if model::entry(&responses, "401").is_none() {
                let r = model::new(MK::APIResponse);
                model::set_v(&r, "description", V::Str("Not Authorized".into()));
                model::put_entry(&responses, "401", r);
            }
            if model::entry(&responses, "403").is_none() {
                let r = model::new(MK::APIResponse);
                model::set_v(&r, "description", V::Str("Not Allowed".into()));
                model::put_entry(&responses, "403", r);
            }
        }
        if known
            && (http == "post" || http == "put")
            && let Some(body) = model::get_obj(&op, "requestBody")
        {
            let mut primitive = false;
            let mut file = false;
            if let Some(content) = model::get_obj(&body, "content") {
                for (_, mt) in model::entries(&content) {
                    if let Some(s) = model::get_obj(&mt, "schema") {
                        let resolved = if model::get_ref(&s).is_some()
                            || model::get_obj(&s, "contentSchema")
                                .is_some_and(|c| model::get_ref(&c).is_some())
                        {
                            resolve_schema(openapi, Some(s.clone()))
                        } else {
                            Some(s.clone())
                        };
                        if let Some(r) = resolved
                            && (has_type(&r, "string")
                                || has_type(&r, "integer")
                                || has_type(&r, "number")
                                || has_type(&r, "boolean"))
                        {
                            primitive = true;
                        }
                    }
                }
                for (name, mt) in model::entries(&content) {
                    if (name == "multipart/form-data" || name == "application/octet-stream")
                        && let Some(s) = model::get_obj(&mt, "schema")
                        && is_file_schema(openapi, &s)
                    {
                        file = true;
                    }
                }
            }
            let responses = model::get_obj(&op, "responses").unwrap();
            if !primitive && !file && model::entry(&responses, "400").is_none() {
                let r = model::new(MK::APIResponse);
                model::set_v(&r, "description", V::Str("Bad Request".into()));
                model::put_entry(&responses, "400", r);
            }
        }
        model::set(&op, METHOD_REF_EXT, None);
    }
}

/// Classes that ArC leaves out of the build because of `@IfBuildProfile` and `@UnlessBuildProfile`.
pub fn excluded_classes(idx: &Index, profiles: &[&str]) -> Result<Vec<ClassId>, String> {
    // `value`, `allOf` and `anyOf` are combined, each one that is not given matches
    let matches = |a: &Anno| {
        let active = |p: &String| profiles.contains(&p.as_str());
        a.str("value")
            .filter(|p| !p.is_empty())
            .is_none_or(|p| active(&p))
            && a.string_array("allOf").is_none_or(|l| l.iter().all(active))
            && a.string_array("anyOf")
                .is_none_or(|l| l.is_empty() || l.iter().any(active))
    };
    let mut excluded = Vec::new();
    for (id, class) in idx.classes.iter().enumerate() {
        for property in [IF_BUILD_PROPERTY, UNLESS_BUILD_PROPERTY] {
            if class.annotation(property).is_some() {
                return Err(format!("@{property} is not supported ({})", class.name));
            }
        }
        if class
            .annotation(IF_BUILD_PROFILE)
            .is_some_and(|a| !matches(a))
            || class.annotation(UNLESS_BUILD_PROFILE).is_some_and(matches)
        {
            excluded.push(id);
        }
    }
    Ok(excluded)
}

/// `HealthOpenAPIFilter` of quarkus-smallrye-health with its default paths below `non_application_root`.
pub fn health_filter(openapi: &M, non_application_root: &str) {
    const TAG: &str = "MicroProfile Health";
    let string = |s: &str| V::Str(s.into());
    let typed = |t: &str| {
        let s = model::schema();
        model::set_type(&s, Some(t));
        s
    };
    let status = || {
        let s = typed("string");
        model::set_v(&s, "enum", V::List(vec![string("UP"), string("DOWN")]));
        s
    };

    let checks = typed("array");
    model::set_v(&checks, "items", V::Obj(model::schema_ref("HealthCheck")));
    let response = typed("object");
    model::add_property(&response, "checks", checks);
    model::add_property(&response, "status", status());

    let data = typed("object");
    model::add_type(&data, "null");
    let check = typed("object");
    model::add_property(&check, "data", data);
    model::add_property(&check, "name", typed("string"));
    model::add_property(&check, "status", status());

    let components = child(openapi, "components", MK::Components);
    model::put_map(&components, "schemas", "HealthResponse", V::Obj(response));
    model::put_map(&components, "schemas", "HealthCheck", V::Obj(check));

    let tag = model::new(MK::Tag);
    model::set_v(&tag, "name", string(TAG));
    model::set_v(
        &tag,
        "description",
        string("Check the health of the application"),
    );
    model::add_list(openapi, "tags", V::Obj(tag));

    // path below the root, description and summary of the path, then description, id and summary of the operation
    let endpoints = [
        [
            "health",
            "MicroProfile Health Endpoint",
            "MicroProfile Health provides a way for your application to distribute information about its \
             healthiness state to state whether or not it is able to function properly",
            "Check the health of the application",
            "microprofile_health_root",
            "An aggregated view of the Liveness, Readiness and Startup of this application",
        ],
        [
            "health/live",
            "MicroProfile Health - Liveness Endpoint",
            "Liveness checks are utilized to tell whether the application should be restarted",
            "Check the liveness of the application",
            "microprofile_health_liveness",
            "The Liveness check of this application",
        ],
        [
            "health/ready",
            "MicroProfile Health - Readiness Endpoint",
            "Readiness checks are used to tell whether the application is able to process requests",
            "Check the readiness of the application",
            "microprofile_health_readiness",
            "The Readiness check of this application",
        ],
        [
            "health/started",
            "MicroProfile Health - Startup Endpoint",
            "Startup checks are an used to tell when the application has started",
            "Check the startup of the application",
            "microprofile_health_startup",
            "The Startup check of this application",
        ],
    ];
    let paths = child(openapi, "paths", MK::Paths);
    for [path, title, purpose, description, id, summary] in endpoints {
        let responses = model::new(MK::APIResponses);
        for (status, reason) in [
            ("200", "OK"),
            ("503", "Service Unavailable"),
            ("500", "Internal Server Error"),
        ] {
            let media_type = model::new(MK::MediaType);
            model::set_v(
                &media_type,
                "schema",
                V::Obj(model::schema_ref("HealthResponse")),
            );
            let content = model::new(MK::Content);
            model::put_entry(&content, "application/json", media_type);
            let response = model::new(MK::APIResponse);
            model::set_v(&response, "description", string(reason));
            model::set_v(&response, "content", V::Obj(content));
            model::put_entry(&responses, status, response);
        }
        let operation = model::new(MK::Operation);
        model::set_v(&operation, "operationId", string(id));
        model::set_v(&operation, "description", string(description));
        model::set_v(&operation, "tags", V::List(vec![string(TAG)]));
        model::set_v(&operation, "summary", string(summary));
        model::set_v(&operation, "responses", V::Obj(responses));
        let item = model::new(MK::PathItem);
        model::set_v(&item, "description", string(title));
        model::set_v(&item, "summary", string(purpose));
        model::set_v(&item, "get", V::Obj(operation));
        model::put_entry(&paths, &format!("{non_application_root}/{path}"), item);
    }
}

/// The model object at `key`, created when it is missing.
fn child(parent: &M, key: &str, kind: MK) -> M {
    model::get_obj(parent, key).unwrap_or_else(|| {
        let c = model::new(kind);
        model::set_v(parent, key, V::Obj(c.clone()));
        c
    })
}

/// `SecurityConfigFilter`.
pub fn security_config_filter(openapi: &M, s: &SecurityScheme) {
    let components = child(openapi, "components", MK::Components);
    let scheme = model::new(MK::SecurityScheme);
    model::set_v(&scheme, "description", V::Str(s.description.clone()));
    model::set_v(&scheme, "type", V::Str(s.scheme_type.clone()));
    model::set_v(&scheme, "scheme", V::Str(s.scheme.clone()));
    if let Some(b) = &s.bearer_format {
        model::set_v(&scheme, "bearerFormat", V::Str(b.clone()));
    }
    let mut schemes = model::get_map(&components, "securitySchemes").unwrap_or_default();
    schemes.insert(s.name.clone(), V::Obj(scheme));
    model::set_v(&components, "securitySchemes", V::Map(schemes));
}

/// `DefaultInfoFilter`.
pub fn default_info_filter(openapi: &M, title: &str, version: &str) {
    let info = child(openapi, "info", MK::Info);
    if !model::has(&info, "title") {
        model::set_v(&info, "title", V::Str(title.into()));
    }
    if !model::has(&info, "version") {
        model::set_v(&info, "version", V::Str(version.into()));
    }
}
