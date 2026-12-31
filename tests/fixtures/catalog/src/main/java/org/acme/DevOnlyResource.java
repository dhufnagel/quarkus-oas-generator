package org.acme;

import io.quarkus.arc.profile.IfBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/dev-only")
@IfBuildProfile("dev")
public class DevOnlyResource {

    @GET
    public String read() {
        return "";
    }
}
