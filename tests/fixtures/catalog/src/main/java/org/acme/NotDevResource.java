package org.acme;

import io.quarkus.arc.profile.UnlessBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/not-dev")
@UnlessBuildProfile("dev")
public class NotDevResource {

    @GET
    public String read() {
        return "";
    }
}
