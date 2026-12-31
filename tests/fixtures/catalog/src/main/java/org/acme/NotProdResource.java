package org.acme;

import io.quarkus.arc.profile.UnlessBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/not-prod")
@UnlessBuildProfile("prod")
public class NotProdResource {

    @GET
    public String read() {
        return "";
    }
}
