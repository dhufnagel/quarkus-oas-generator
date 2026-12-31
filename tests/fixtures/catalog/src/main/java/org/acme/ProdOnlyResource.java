package org.acme;

import io.quarkus.arc.profile.IfBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/prod-only")
@IfBuildProfile("prod")
public class ProdOnlyResource {

    @GET
    public String read() {
        return "";
    }
}
