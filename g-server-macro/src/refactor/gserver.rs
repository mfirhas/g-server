use ::syn::Result;

pub(crate) struct GServer {
    pub(crate) servers: Vec<crate::server::Server>,
}

// impl GServer {
//     pub(crate) fn try_new(servers: Vec<Server>) -> Result<Self> {
//         validate_servers(&servers)?;
//         validate_global_config(&servers)?;
//         Ok(Self { servers })
//     }
// }
