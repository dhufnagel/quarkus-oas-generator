package org.acme;

import io.quarkus.security.Authenticated;
import jakarta.annotation.security.RolesAllowed;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

/** The role of the class applies to every method without an annotation of the same kind. */
@Path("audit-trail/")
@RolesAllowed("auditor")
public class AuditTrailResource {

    @GET
    public String readTrail() {
        return "";
    }

    @GET
    @Path("/summary")
    @RolesAllowed("reader")
    public String readSummary() {
        return "";
    }

    @GET
    @Path("/own")
    @Authenticated
    public String readOwnTrail() {
        return "";
    }
}
