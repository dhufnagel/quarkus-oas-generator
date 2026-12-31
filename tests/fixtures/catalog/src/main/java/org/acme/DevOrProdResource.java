package org.acme;

import io.quarkus.arc.profile.IfBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/dev-or-prod")
@IfBuildProfile(anyOf = {"dev", "prod"})
public class DevOrProdResource {

    @GET
    public String read() {
        return "";
    }
}
